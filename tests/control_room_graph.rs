use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Command as StdCommand, Stdio};
use tempfile::TempDir;

fn setup_workspace(tmp: &TempDir) -> std::path::PathBuf {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("init").arg("workspace").current_dir(tmp);
    cmd.assert().success();
    tmp.path().join("workspace").to_path_buf()
}

fn new_pack(ws: &std::path::Path, name: &str) {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("new-pack").arg(name).current_dir(ws);
    cmd.assert().success();
}

fn export_graph(ws: &std::path::Path) -> Value {
    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("graph").arg("export").current_dir(ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Control room graph exported"));

    let graph_path = ws.join(".motherforge/control-room/system-graph.json");
    let raw = fs::read_to_string(graph_path).expect("system graph JSON should exist");
    serde_json::from_str(&raw).expect("system graph should parse")
}

fn node_exists(graph: &Value, node_type: &str) -> bool {
    graph["nodes"].as_array().unwrap().iter().any(|node| {
        node["node_type"].as_str() == Some(node_type) && node["evidence"].as_array().is_some()
    })
}

#[test]
fn test_graph_export_after_new_pack_writes_artifacts() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);
    new_pack(&ws, "graph-pack");

    let graph = export_graph(&ws);

    assert_eq!(graph["schema_version"], "motherforge.system_graph/v0");
    assert_eq!(graph["pack_count"], 1);
    assert!(ws
        .join(".motherforge/control-room/system-graph.md")
        .exists());
    assert!(ws
        .join(".motherforge/control-room/build-surfaces.json")
        .exists());
    assert!(graph["nodes"].as_array().unwrap().len() > 10);
    assert!(graph["edges"].as_array().unwrap().len() > 10);
    assert!(graph["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|node| { node["health_reason"].as_str().unwrap_or_default().len() > 4 }));
}

#[test]
fn test_graph_includes_core_node_types() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);
    new_pack(&ws, "typed-pack");

    let graph = export_graph(&ws);

    for node_type in [
        "ecosystem",
        "inspector",
        "intent",
        "action_graph",
        "testbench",
        "memory",
        "validator",
        "tool",
        "runtime",
        "structure_proposal",
    ] {
        assert!(
            node_exists(&graph, node_type),
            "missing node type {node_type}"
        );
    }

    for id in [
        "system:motherlabs",
        "system:internal-operating-system",
        "system:motherforge",
        "system:control-room-graph",
    ] {
        assert!(
            graph["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|node| { node["id"].as_str() == Some(id) }),
            "missing separated ecosystem node {id}"
        );
    }
}

#[test]
fn test_graph_marks_weak_pack_pressure() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);
    new_pack(&ws, "weak-pack");

    fs::write(
        ws.join("specs/weak-pack/intent.yaml"),
        r#"semantic_intents:
  - name: "weak-intent"
    raw_intent: "send it"
    source: "test"
    semantic_authority: "alex"
    desired_outcome: "outward send"
    authority_boundary: "none"
    ambiguity_level: "high"
    confidence: "low"
excavated_meanings:
  - name: "weak-meaning"
    intent_ref: "weak-intent"
    inferred_meaning: "send outward message"
    assumptions: []
    non_goals: []
    semantic_questions: []
    confidence: "low"
    promotion_target: "action_graph"
action_graphs:
  - name: "weak-action-graph"
    meaning_ref: "weak-meaning"
    nodes:
      - id: "send"
        name: "Send public message"
        action: "send a public message"
        skill_route: ""
        authority_class: "email"
        approval_required: false
        audit_required: false
        validation_gate: ""
        required_evidence: []
        promotion_target: ""
    stop_condition: ""
    report_contract: ""
"#,
    )
    .unwrap();

    let graph = export_graph(&ws);
    let has_red_action = graph["nodes"].as_array().unwrap().iter().any(|node| {
        node["node_type"].as_str() == Some("action") && node["health"].as_str() == Some("red")
    });
    assert!(has_red_action, "expected red action node");
    assert!(graph["gauges"].as_array().unwrap().iter().any(|gauge| {
        gauge["name"].as_str() == Some("high_risk_approval_gates")
            && gauge["value"].as_u64().unwrap_or_default() > 0
    }));
}

#[test]
fn test_graph_tasks_orders_pressure_before_advice() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);
    new_pack(&ws, "task-pack");

    fs::write(
        ws.join("specs/task-pack/intent.yaml"),
        r#"semantic_intents:
  - name: "weak-intent"
    raw_intent: "send it"
    source: "test"
    semantic_authority: "alex"
    desired_outcome: "outward send"
    authority_boundary: "none"
    ambiguity_level: "high"
    confidence: "low"
excavated_meanings:
  - name: "weak-meaning"
    intent_ref: "weak-intent"
    inferred_meaning: "send outward message"
    assumptions: []
    non_goals: []
    semantic_questions: []
    confidence: "low"
    promotion_target: "action_graph"
action_graphs:
  - name: "weak-action-graph"
    meaning_ref: "weak-meaning"
    nodes:
      - id: "send"
        name: "Send public message"
        action: "send a public message"
        skill_route: ""
        authority_class: "email"
        approval_required: false
        audit_required: false
        validation_gate: ""
        required_evidence: []
        promotion_target: ""
    stop_condition: ""
    report_contract: ""
"#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("motherforge").unwrap();
    cmd.arg("graph").arg("tasks").current_dir(&ws);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Control room build surfaces"))
        .stdout(predicate::str::contains("P10"));

    let raw = fs::read_to_string(ws.join(".motherforge/control-room/build-surfaces.json"))
        .expect("build surfaces JSON should exist");
    let tasks: Value = serde_json::from_str(&raw).expect("build surfaces should parse");
    let first = &tasks.as_array().unwrap()[0];
    assert_eq!(first["priority"], 10);
    assert_eq!(first["state"], "red");
    assert!(first["owner_agent"].as_str().unwrap().contains("Agent"));
    assert!(first["required_proof"].as_str().unwrap().len() > 4);
}

#[test]
fn test_graph_serve_returns_html_and_json() {
    let tmp = TempDir::new().unwrap();
    let ws = setup_workspace(&tmp);
    new_pack(&ws, "serve-pack");

    let bin = assert_cmd::cargo::cargo_bin("motherforge");
    let mut child = StdCommand::new(bin)
        .arg("graph")
        .arg("serve")
        .arg("--port")
        .arg("0")
        .current_dir(&ws)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("server should spawn");

    let stdout = child.stdout.take().expect("server stdout");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .expect("server should print URL");
    let url = line
        .trim()
        .strip_prefix("Control room: http://")
        .expect("server URL line");
    let mut parts = url.split(':');
    let host = parts.next().unwrap();
    let port: u16 = parts.next().unwrap().parse().unwrap();
    assert_eq!(host, "127.0.0.1");

    let html = http_get(port, "/");
    assert!(html.contains("Motherlabs Ecosystem Control Room"));

    let json = http_get(port, "/system-graph.json");
    assert!(json.contains("motherforge.system_graph/v0"));

    child.kill().expect("server should stop");
    let _ = child.wait();
}

fn http_get(port: u16, path: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect to server");
    let request = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}
