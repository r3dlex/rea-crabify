//! Opt-in integration test against the real rea binary.
//!
//! Run with a pinned rea installed on PATH:
//! `cargo test -p crabify --test real_rea -- --ignored`.

use crabify::engine::RealEngine;

#[test]
#[ignore = "requires real rea 7.x and Node 22+ on PATH"]
fn real_rea_engine_probe() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    let out = crabify::run_with_engine(["-C", root, "engine", "probe"], &RealEngine);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    let evidence =
        std::fs::read_to_string(dir.path().join(".crabify/evidence/engine.json")).unwrap();
    let record: serde_json::Value = serde_json::from_str(&evidence).unwrap();
    assert_eq!(record["transport"], "mcp");
    assert_ne!(
        record["tools"].as_array().unwrap().len(),
        0,
        "the real rea advertises no tools"
    );
}
