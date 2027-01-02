//! Integration tests for ticket 03: preflight, doctor and engine probe.
//!
//! The engine is injected through the public `Engine` trait for deterministic
//! tests; the real process adapter is exercised by `real_rea.rs`.

mod test_support;

use crabify::engine::rea_pin::{REA_MAX_EXCLUSIVE, REA_PIN};
use crabify::engine::{Engine, EngineError, McpProbe, NodeInfo, Probe, ReaInfo};
use rmcp::model::{
    Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt, service::RequestContext};
use std::fs;
use test_support::FakeEngine;

fn init_command<'a>(root: &'a str, kind: &'a str, path: &'a str) -> Vec<&'a str> {
    vec![
        "-C",
        root,
        "init",
        "--kind",
        kind,
        path,
        "--basis",
        "own-code",
        "--statement",
        "Own code.",
    ]
}

fn assert_missing_rea(out: &crabify::Outcome) {
    assert_eq!(out.code, 3, "stderr: {}", out.stderr);
    assert!(
        out.stderr
            .contains("rea not found: install with `npx rea-agents setup`"),
        "stderr: {}",
        out.stderr
    );
}

fn assert_node_22_error(out: &crabify::Outcome) {
    assert_eq!(out.code, 3, "stderr: {}", out.stderr);
    assert!(out.stderr.contains("Node 22"), "stderr: {}", out.stderr);
    assert!(
        out.stderr.contains("npx rea-agents setup"),
        "stderr: {}",
        out.stderr
    );
}

#[test]
fn missing_rea_exits_3_before_any_reports_for_all_input_kinds() {
    let engine = FakeEngine::missing_rea();

    let out = crabify::run_with_engine(["doctor"], &engine);
    assert_missing_rea(&out);

    let source = tempfile::tempdir().unwrap();
    let source_root = source.path().to_str().unwrap();
    let out = crabify::run_with_engine(init_command(source_root, "source", "."), &engine);
    assert_missing_rea(&out);
    assert!(!source.path().join(".crabify").exists());

    let binary = tempfile::tempdir().unwrap();
    fs::write(binary.path().join("prog.bin"), b"binary").unwrap();
    let binary_root = binary.path().to_str().unwrap();
    let out = crabify::run_with_engine(init_command(binary_root, "binary", "prog.bin"), &engine);
    assert_missing_rea(&out);
    assert!(!binary.path().join(".crabify").exists());

    let spec = tempfile::tempdir().unwrap();
    fs::write(spec.path().join("spec.md"), b"# spec").unwrap();
    let spec_root = spec.path().to_str().unwrap();
    let out = crabify::run_with_engine(init_command(spec_root, "spec", "spec.md"), &engine);
    assert_missing_rea(&out);
    assert!(!spec.path().join(".crabify").exists());

    let capture = crabify::run_with_engine(
        ["-C", source_root, "capture", "run", "scenario.toml"],
        &engine,
    );
    assert_missing_rea(&capture);
    assert!(!source.path().join(".crabify").exists());

    let receipt = crabify::run_with_engine(
        ["-C", source_root, "receipt", "verify", "u-missing"],
        &engine,
    );
    assert_missing_rea(&receipt);
    assert!(!source.path().join(".crabify").exists());
}

#[test]
fn old_or_missing_node_exits_3_with_node_22_message() {
    for engine in [
        FakeEngine::available().node_version("20.0.0"),
        FakeEngine::available().missing_node(),
    ] {
        let out = crabify::run_with_engine(["doctor"], &engine);
        assert_node_22_error(&out);

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_str().unwrap();
        let out = crabify::run_with_engine(init_command(root, "source", "."), &engine);
        assert_node_22_error(&out);
        assert!(!dir.path().join(".crabify").exists());

        let capture =
            crabify::run_with_engine(["-C", root, "capture", "run", "scenario.toml"], &engine);
        assert_node_22_error(&capture);
        assert!(!dir.path().join(".crabify").exists());
    }
}

#[test]
fn version_and_help_exit_0_without_rea_or_node() {
    let engine = FakeEngine::missing_rea().missing_node();
    for args in [vec!["--version"], vec!["--help"]] {
        let out = crabify::run_with_engine(args, &engine);
        assert_eq!(out.code, 0, "stderr: {}", out.stderr);
        assert_eq!(out.stderr, "");
        assert!(out.stdout.contains("crabify"));
    }
}

#[test]
fn doctor_reports_required_and_optional_tools() {
    let engine = FakeEngine::available();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    fs::create_dir_all(dir.path().join(".crabify")).unwrap();
    fs::write(
        dir.path().join(".crabify/config.toml"),
        "schema = \"crabify.config/1\"\nkind = \"source\"\npath = \".\"\nlanguage = \"c\"\n",
    )
    .unwrap();
    let out = crabify::run_with_engine(["-C", root, "doctor", "--json"], &engine);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert_eq!(out.stderr, "");
    let report: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(report["rea"]["version"], REA_PIN);
    assert_eq!(report["rea"]["pin"], REA_PIN);
    assert!(
        report["rea"]["range"].as_str().unwrap().starts_with(">=7."),
        "range: {}",
        report["rea"]["range"]
    );
    assert_eq!(report["node"]["version"], "26.0.0");
    assert_eq!(report["rea"]["mcp_reachable"], true);
    assert!(report["rea_tools"].is_array());
    assert!(report["harnesses"].is_array());
    assert!(report["rustc"].is_object() || report["rustc"].is_string());
    for name in ["c2rust", "cargo-fuzz", "miri", "kani"] {
        assert!(
            report["optional_tools"][name].is_object(),
            "optional_tools.{name} missing"
        );
    }
    let language_toolchain = &report["language_toolchain"];
    assert_eq!(language_toolchain["language"], "c");
    let toolchain = &language_toolchain["toolchain"];
    assert!(
        toolchain["version"].is_string()
            || toolchain["available"] == serde_json::Value::Bool(false),
        "language toolchain probe missing: {toolchain}"
    );
}

#[test]
fn doctor_human_success_uses_stdout_and_reports_pin_range_and_tool_count() {
    let engine = FakeEngine::available();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    let out = crabify::run_with_engine(["-C", root, "doctor"], &engine);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert_eq!(out.stderr, "");
    assert!(out.stdout.contains(REA_PIN), "stdout: {}", out.stdout);
    assert!(out.stdout.contains("range >="), "stdout: {}", out.stdout);
    assert!(out.stdout.contains("tools 1"), "stdout: {}", out.stdout);
}

#[derive(Clone)]
struct FakeReaServer {
    version: String,
}

impl ServerHandler for FakeReaServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("rea", self.version.clone()))
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(vec![Tool::new(
            "capture_process",
            "fake rea tool",
            serde_json::Map::new(),
        )]))
    }
}

struct McpServerEngine {
    server_version: String,
    base: FakeEngine,
}

impl McpServerEngine {
    fn new(server_version: &str) -> Self {
        Self {
            server_version: server_version.to_owned(),
            base: FakeEngine::available(),
        }
    }
}

impl Engine for McpServerEngine {
    fn node(&self) -> Probe<NodeInfo> {
        self.base.node()
    }

    fn rea(&self) -> Probe<ReaInfo> {
        self.base.rea()
    }

    fn mcp_probe(&self) -> Result<McpProbe, EngineError> {
        let version = self.server_version.clone();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let (server_io, client_io) = tokio::io::duplex(4096);
            let server = FakeReaServer { version };
            let server_task = tokio::spawn(async move {
                let running = server.serve(server_io).await.unwrap();
                let _ = running.waiting().await;
            });
            let result = crabify::engine::probe_mcp_transport(client_io).await;
            server_task.abort();
            result
        })
    }
}

#[test]
fn fake_mcp_server_7_x_passes_engine_probe_and_8_x_fails_exit_3() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    fs::create_dir_all(dir.path().join(".crabify")).unwrap();
    let ok = crabify::run_with_engine(
        ["-C", root, "engine", "probe"],
        &McpServerEngine::new(REA_PIN),
    );
    assert_eq!(ok.code, 0, "stderr: {}", ok.stderr);
    let evidence = fs::read_to_string(dir.path().join(".crabify/evidence/engine.json")).unwrap();
    let record: serde_json::Value = serde_json::from_str(&evidence).unwrap();
    assert_eq!(record["transport"], "mcp");
    assert_eq!(record["rea"], REA_PIN);
    assert_eq!(record["tools"][0], "capture_process");

    let bad_dir = tempfile::tempdir().unwrap();
    let bad_root = bad_dir.path().to_str().unwrap();
    fs::create_dir_all(bad_dir.path().join(".crabify")).unwrap();
    let bad = crabify::run_with_engine(
        ["-C", bad_root, "engine", "probe"],
        &McpServerEngine::new(REA_MAX_EXCLUSIVE),
    );
    assert_eq!(bad.code, 3, "stderr: {}", bad.stderr);
    assert!(
        bad.stderr.contains("outside supported range"),
        "stderr: {}",
        bad.stderr
    );
    assert!(
        !bad_dir
            .path()
            .join(".crabify/evidence/engine.json")
            .exists()
    );
}

#[test]
fn engine_status_falls_back_to_cli_when_mcp_is_unreachable() {
    let engine =
        FakeEngine::available().with_mcp(Err(EngineError::Protocol("mcp unavailable".to_owned())));
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".crabify")).unwrap();
    let root = dir.path().to_str().unwrap();
    let out = crabify::run_with_engine(["-C", root, "engine", "status"], &engine);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    let evidence = fs::read_to_string(dir.path().join(".crabify/evidence/engine.json")).unwrap();
    let record: serde_json::Value = serde_json::from_str(&evidence).unwrap();
    assert_eq!(record["transport"], "cli");
    assert_eq!(record["rea"], REA_PIN);
}

#[test]
fn engine_probe_json_success_is_one_document() {
    let engine = FakeEngine::available();
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".crabify")).unwrap();
    let root = dir.path().to_str().unwrap();
    let out = crabify::run_with_engine(["-C", root, "--json", "engine", "probe"], &engine);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert_eq!(out.stderr, "");
    let value: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(value["transport"], "mcp");
    assert_eq!(value["rea"], REA_PIN);
}
