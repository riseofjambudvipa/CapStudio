// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Incremental DAG Evaluation Graph
// Module:      crates/capstudio-graph/src/dag.rs
// Purpose:     Cycle-free dependency graph using `petgraph` with dirty-bit
//              incremental invalidation so unchanged branches never recompute.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Acyclic DAG enforced on edge insertion; dirty propagation only
//              marks downstream dependents; outputs are guaranteed finite `f64`.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use std::collections::{BTreeMap, VecDeque};

use compact_str::CompactString;
use petgraph::Direction;
use petgraph::algo::{has_path_connecting, toposort};
use petgraph::stable_graph::{NodeIndex, StableDiGraph};

use crate::error::{GraphError, GraphResult};
use crate::expression::KeyframeExpressionEvaluator;

/// Definition of a node inside [`EvaluationGraph`].
#[derive(Debug, Clone)]
pub enum NodeKind {
    /// Leaf scalar parameter (e.g., opacity, scale, gain).
    Constant(f64),
    /// Sandboxed Rhai expression referencing upstream dependency node names and `t`.
    Expression(String),
}

struct GraphNode {
    name: CompactString,
    kind: NodeKind,
    cached_value: Option<f64>,
    dirty: bool,
    eval_count: u64,
}

/// Incremental acyclic evaluation graph for timeline parameters and effects.
pub struct EvaluationGraph {
    dag: StableDiGraph<GraphNode, ()>,
    index_by_name: BTreeMap<CompactString, NodeIndex>,
    evaluator: KeyframeExpressionEvaluator,
    last_time: Option<f64>,
}

impl Default for EvaluationGraph {
    fn default() -> Self {
        Self::new(KeyframeExpressionEvaluator::default())
    }
}

impl EvaluationGraph {
    /// Creates an empty evaluation graph using the supplied expression sandbox.
    #[must_use]
    pub fn new(evaluator: KeyframeExpressionEvaluator) -> Self {
        Self {
            dag: StableDiGraph::new(),
            index_by_name: BTreeMap::new(),
            evaluator,
            last_time: None,
        }
    }

    /// Registers a named node in the graph.
    pub fn add_node(&mut self, name: impl Into<CompactString>, kind: NodeKind) -> GraphResult<()> {
        let name = name.into();
        if self.index_by_name.contains_key(&name) {
            return Err(GraphError::DuplicateNode(name));
        }
        if let NodeKind::Constant(v) = kind
            && !v.is_finite()
        {
            return Err(GraphError::NonFiniteResult(name));
        }
        let idx = self.dag.add_node(GraphNode {
            name: name.clone(),
            kind,
            cached_value: None,
            dirty: true,
            eval_count: 0,
        });
        self.index_by_name.insert(name, idx);
        Ok(())
    }

    /// Adds a directed dependency edge `from -> to` (`to` depends on `from`),
    /// rejecting cycles immediately.
    pub fn add_dependency(&mut self, from: &str, to: &str) -> GraphResult<()> {
        let from_idx = self.lookup(from)?;
        let to_idx = self.lookup(to)?;

        if from_idx == to_idx || has_path_connecting(&self.dag, to_idx, from_idx, None) {
            return Err(GraphError::CycleDetected {
                from: CompactString::new(from),
                to: CompactString::new(to),
            });
        }

        if !self.dag.contains_edge(from_idx, to_idx) {
            self.dag.add_edge(from_idx, to_idx, ());
            self.mark_dirty_downstream(to_idx);
        }
        Ok(())
    }

    /// Updates a constant input node and marks ONLY its downstream subgraph dirty.
    pub fn set_constant(&mut self, name: &str, value: f64) -> GraphResult<()> {
        if !value.is_finite() {
            return Err(GraphError::NonFiniteResult(CompactString::new(name)));
        }
        let idx = self.lookup(name)?;
        let changed = match self.dag[idx].kind {
            NodeKind::Constant(prev) => (prev - value).abs() > f64::EPSILON,
            NodeKind::Expression(_) => true,
        };
        if changed {
            self.dag[idx].kind = NodeKind::Constant(value);
            self.mark_dirty_downstream(idx);
        }
        Ok(())
    }

    /// Evaluates dirty nodes in topological order at time `t` and returns
    /// the current cached value of `target`.
    pub fn evaluate(&mut self, target: &str, t: f64) -> GraphResult<f64> {
        if !t.is_finite() {
            return Err(GraphError::NonFiniteResult(CompactString::new("t")));
        }
        let target_idx = self.lookup(target)?;

        if self
            .last_time
            .is_some_and(|prev| (prev - t).abs() > f64::EPSILON)
        {
            self.mark_expressions_dirty();
        }
        self.last_time = Some(t);

        let order = toposort(&self.dag, None).map_err(|cycle| {
            let name = self.dag[cycle.node_id()].name.clone();
            GraphError::CycleDetected {
                from: name.clone(),
                to: name,
            }
        })?;

        for idx in order {
            if !self.dag[idx].dirty && self.dag[idx].cached_value.is_some() {
                continue;
            }
            let value = match &self.dag[idx].kind {
                NodeKind::Constant(v) => *v,
                NodeKind::Expression(expr) => {
                    let bindings: Vec<(CompactString, f64)> = self
                        .dag
                        .neighbors_directed(idx, Direction::Incoming)
                        .map(|dep_idx| {
                            let dep = &self.dag[dep_idx];
                            (dep.name.clone(), dep.cached_value.unwrap_or(0.0))
                        })
                        .collect();
                    let node_name = self.dag[idx].name.clone();
                    self.evaluator.eval_f64(&node_name, expr, t, &bindings)?
                }
            };
            let node = &mut self.dag[idx];
            node.cached_value = Some(value);
            node.dirty = false;
            node.eval_count += 1;
        }

        self.dag[target_idx]
            .cached_value
            .ok_or_else(|| GraphError::MissingNode(CompactString::new(target)))
    }

    /// Returns how many times a node has been recomputed (useful for incremental cache tests).
    pub fn eval_count(&self, name: &str) -> GraphResult<u64> {
        let idx = self.lookup(name)?;
        Ok(self.dag[idx].eval_count)
    }

    fn lookup(&self, name: &str) -> GraphResult<NodeIndex> {
        self.index_by_name
            .get(name)
            .copied()
            .ok_or_else(|| GraphError::MissingNode(CompactString::new(name)))
    }

    fn mark_dirty_downstream(&mut self, start: NodeIndex) {
        let mut queue = VecDeque::from([start]);
        while let Some(curr) = queue.pop_front() {
            if self.dag[curr].dirty && curr != start {
                continue;
            }
            self.dag[curr].dirty = true;
            for next in self.dag.neighbors_directed(curr, Direction::Outgoing) {
                queue.push_back(next);
            }
        }
    }

    fn mark_expressions_dirty(&mut self) {
        let expr_nodes: Vec<NodeIndex> = self
            .dag
            .node_indices()
            .filter(|&idx| matches!(self.dag[idx].kind, NodeKind::Expression(_)))
            .collect();
        for idx in expr_nodes {
            self.mark_dirty_downstream(idx);
        }
    }
}
