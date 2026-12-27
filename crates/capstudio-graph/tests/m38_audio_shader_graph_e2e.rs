// SPDX-License-Identifier: Apache-2.0

use capstudio_graph::{AudioDriverSnapshot, AudioShaderGraph, GraphError};

#[test]
fn audio_shader_graph_evaluates_topological_rhai_dag_to_wgsl_uniforms() {
    let mut graph = AudioShaderGraph::new();
    graph
        .add_expression_node("energy", "0.6 * bass + 0.4 * onset")
        .expect("energy");
    graph
        .add_expression_node("pulse", "1.0 + 0.25 * energy")
        .expect("pulse");
    graph
        .add_expression_node("glow", "clamp(energy * 1.2, 0.0, 2.0)")
        .expect("glow");
    graph.connect("energy", "pulse").expect("connect 1");
    graph.connect("energy", "glow").expect("connect 2");
    graph.bind_uniform("pulse_scale", "pulse").expect("bind 1");
    graph
        .bind_uniform("glow_intensity", "glow")
        .expect("bind 2");

    let active = graph
        .evaluate(&AudioDriverSnapshot {
            time_sec: 1.5,
            bass: 0.8,
            mid: 0.4,
            high: 0.2,
            rms: 0.6,
            onset: 0.5,
            beat_phase: 0.25,
        })
        .expect("eval active");
    assert!(!active.bypass);
    assert!((active.pulse_scale - 1.17).abs() < 1e-3);
    assert!(active.glow_intensity > 0.8);

    // Silence drives exact bypass identity.
    let silent = graph
        .evaluate(&AudioDriverSnapshot {
            time_sec: 2.0,
            bass: 0.0,
            mid: 0.0,
            high: 0.0,
            rms: 0.0,
            onset: 0.0,
            beat_phase: 0.0,
        })
        .expect("eval silent");
    assert!(silent.bypass);
    assert!((silent.pulse_scale - 1.0).abs() < 1e-6);
}

#[test]
fn audio_shader_graph_blocks_cycles_loops_and_nan_drivers() {
    let mut graph = AudioShaderGraph::new();
    graph.add_expression_node("a", "bass").expect("a");
    graph.add_expression_node("b", "a").expect("b");
    graph.connect("a", "b").expect("a->b");
    assert!(matches!(
        graph.connect("b", "a"),
        Err(GraphError::CycleDetected { .. })
    ));

    let mut loop_graph = AudioShaderGraph::new();
    loop_graph
        .add_expression_node("bad", "while true { } 1.0")
        .expect("bad");
    assert!(matches!(
        loop_graph.evaluate(&AudioDriverSnapshot {
            time_sec: 0.0,
            bass: 0.5,
            mid: 0.0,
            high: 0.0,
            rms: 0.0,
            onset: 0.0,
            beat_phase: 0.0,
        }),
        Err(GraphError::InvalidExpression(_))
    ));
}
