// SPDX-License-Identifier: Apache-2.0

//! Blender-free code-first 3D scene graph, CSG cutaway planes, and procedural Roundfolk rigs.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Add;

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

/// 3D vector in right-handed Y-up world coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    /// Creates a new `Vec3`.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Zero vector `(0, 0, 0)`.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Unit scale vector `(1, 1, 1)`.
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);

    /// Returns `true` if all components are finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// Dot product of two 3D vectors.
    #[must_use]
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    /// Euclidean length.
    #[must_use]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Component-wise multiplication.
    #[must_use]
    pub fn mul_componentwise(self, rhs: Self) -> Self {
        Self::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

/// Local 3D transform (translation, XYZ Euler radians, positive non-zero scale).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform3D {
    pub translation: Vec3,
    pub rotation_euler_rad: Vec3,
    pub scale: Vec3,
}

impl Default for Transform3D {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation_euler_rad: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}

impl Transform3D {
    /// Validates that all transform components are finite and scale is strictly positive.
    pub fn validate(&self) -> VfxResult<()> {
        if !self.translation.is_finite() || !self.rotation_euler_rad.is_finite() {
            return Err(VfxError::InvalidTransform {
                reason: "translation and rotation must be finite",
            });
        }
        if !self.scale.is_finite()
            || self.scale.x <= 0.0
            || self.scale.y <= 0.0
            || self.scale.z <= 0.0
        {
            return Err(VfxError::InvalidTransform {
                reason: "scale must be finite and strictly positive",
            });
        }
        Ok(())
    }
}

/// Half-space cutaway clipping plane (`dot(normal, p) + offset = 0`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CutawayPlane {
    normal: Vec3,
    offset: f32,
}

impl CutawayPlane {
    /// Constructs a normalized cutaway plane; rejects zero-length or non-finite normals.
    pub fn new(normal: Vec3, offset: f32) -> VfxResult<Self> {
        if !normal.is_finite() || !offset.is_finite() {
            return Err(VfxError::InvalidCutawayPlane {
                reason: "plane normal and offset must be finite",
            });
        }
        let len = normal.length();
        if len <= 1e-6 {
            return Err(VfxError::InvalidCutawayPlane {
                reason: "plane normal must have non-zero length",
            });
        }
        Ok(Self {
            normal: Vec3::new(normal.x / len, normal.y / len, normal.z / len),
            offset,
        })
    }

    /// Returns the unit plane normal.
    #[must_use]
    pub const fn normal(&self) -> Vec3 {
        self.normal
    }

    /// Signed distance from `point` to the cutaway plane.
    #[must_use]
    pub fn signed_distance(&self, point: Vec3) -> f32 {
        self.normal.dot(point) + self.offset
    }

    /// Returns `true` if `point` lies on the clipped-away negative half-space.
    #[must_use]
    pub fn is_clipped(&self, point: Vec3) -> bool {
        self.signed_distance(point) < 0.0
    }
}

/// Procedural Roundfolk / Stickman character rig evaluated deterministically without Blender.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RoundfolkRig {
    pub head_radius: f32,
    pub torso_height: f32,
    pub limb_swing_amplitude_rad: f32,
}

/// Evaluated procedural joint angles for a Roundfolk character at a given animation phase.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RoundfolkPose {
    pub left_arm_rad: f32,
    pub right_arm_rad: f32,
    pub left_leg_rad: f32,
    pub right_leg_rad: f32,
    pub torso_bob_y: f32,
}

impl RoundfolkRig {
    /// Evaluates a smooth, deterministic walk-cycle pose for `phase_rad`.
    pub fn evaluate_walk_cycle(&self, phase_rad: f32) -> VfxResult<RoundfolkPose> {
        if !phase_rad.is_finite()
            || !self.head_radius.is_finite()
            || self.head_radius <= 0.0
            || !self.torso_height.is_finite()
            || self.torso_height <= 0.0
            || !self.limb_swing_amplitude_rad.is_finite()
        {
            return Err(VfxError::InvalidConfig {
                reason: "roundfolk rig dimensions and phase must be finite and positive",
            });
        }
        let swing = phase_rad.sin() * self.limb_swing_amplitude_rad;
        let bob = (phase_rad * 2.0).sin().abs() * (self.torso_height * 0.04);
        Ok(RoundfolkPose {
            left_arm_rad: swing,
            right_arm_rad: -swing,
            left_leg_rad: -swing,
            right_leg_rad: swing,
            torso_bob_y: bob,
        })
    }
}

/// Typed payload of a 3D VFX scene node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VfxNodeKind {
    Camera {
        fov_y_deg: f32,
        near: f32,
        far: f32,
    },
    CutawaySolid {
        half_extents: Vec3,
        cutaway_plane: CutawayPlane,
    },
    Roundfolk(RoundfolkRig),
    KeyLight {
        intensity: f32,
    },
}

/// A single node inside the Blender-free 3D VFX scene graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VfxSceneNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub local_transform: Transform3D,
    pub kind: VfxNodeKind,
}

/// Deterministic hierarchical 3D scene graph with cycle and transform guards.
#[derive(Debug, Default)]
pub struct VfxSceneGraph {
    nodes: BTreeMap<String, VfxSceneNode>,
}

impl VfxSceneGraph {
    /// Creates an empty 3D scene graph.
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
        }
    }

    /// Inserts a validated node into the scene graph.
    pub fn add_node(&mut self, node: VfxSceneNode) -> VfxResult<()> {
        if node.id.trim().is_empty() {
            return Err(VfxError::InvalidConfig {
                reason: "node id must not be empty",
            });
        }
        if self.nodes.contains_key(&node.id) {
            return Err(VfxError::DuplicateNodeId { node_id: node.id });
        }
        node.local_transform.validate()?;

        if let VfxNodeKind::Camera {
            fov_y_deg,
            near,
            far,
        } = node.kind
            && (!fov_y_deg.is_finite()
                || !(5.0..=170.0).contains(&fov_y_deg)
                || !near.is_finite()
                || !far.is_finite()
                || near <= 0.0
                || far <= near)
        {
            return Err(VfxError::InvalidConfig {
                reason: "camera fov/near/far planes are invalid",
            });
        }

        if let Some(ref parent_id) = node.parent_id {
            if parent_id == &node.id {
                return Err(VfxError::CycleDetected { node_id: node.id });
            }
            if !self.nodes.contains_key(parent_id) {
                return Err(VfxError::UnknownParentNode {
                    parent_id: parent_id.clone(),
                });
            }
        }

        self.nodes.insert(node.id.clone(), node);
        Ok(())
    }

    /// Reparents an existing node while rejecting ancestor cycles.
    pub fn reparent_node(&mut self, node_id: &str, new_parent_id: Option<&str>) -> VfxResult<()> {
        if !self.nodes.contains_key(node_id) {
            return Err(VfxError::UnknownParentNode {
                parent_id: node_id.to_owned(),
            });
        }
        if let Some(parent_id) = new_parent_id {
            if !self.nodes.contains_key(parent_id) {
                return Err(VfxError::UnknownParentNode {
                    parent_id: parent_id.to_owned(),
                });
            }
            let mut cursor = Some(parent_id.to_owned());
            let mut visited = BTreeSet::new();
            while let Some(curr) = cursor {
                if curr == node_id || !visited.insert(curr.clone()) {
                    return Err(VfxError::CycleDetected {
                        node_id: node_id.to_owned(),
                    });
                }
                cursor = self.nodes.get(&curr).and_then(|n| n.parent_id.clone());
            }
        }
        if let Some(node) = self.nodes.get_mut(node_id) {
            node.parent_id = new_parent_id.map(str::to_owned);
        }
        Ok(())
    }

    /// Evaluates the composed world-space position of `node_id` by walking the ancestor chain.
    pub fn evaluate_world_position(&self, node_id: &str) -> VfxResult<Vec3> {
        let mut chain = Vec::new();
        let mut cursor = Some(node_id.to_owned());
        let mut visited = BTreeSet::new();
        while let Some(curr) = cursor {
            if !visited.insert(curr.clone()) {
                return Err(VfxError::CycleDetected { node_id: curr });
            }
            let node = self
                .nodes
                .get(&curr)
                .ok_or_else(|| VfxError::UnknownParentNode {
                    parent_id: curr.clone(),
                })?;
            chain.push(node);
            cursor = node.parent_id.clone();
        }
        chain.reverse();

        let mut world_pos = Vec3::ZERO;
        let mut world_scale = Vec3::ONE;
        for node in chain {
            world_pos = world_pos + node.local_transform.translation.mul_componentwise(world_scale);
            world_scale = world_scale.mul_componentwise(node.local_transform.scale);
        }
        Ok(world_pos)
    }

    /// Returns the total number of registered nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns `true` when the scene graph contains no nodes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
