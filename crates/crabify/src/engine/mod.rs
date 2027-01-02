//! rea engine adapter: probes Node and rea, connects to rea over MCP or its
//! CLI, and validates the rea version range (spec §3.1, CRB-004).

pub mod rea_pin;

use rmcp::model::{ClientCapabilities, ClientConfig, Implementation};
use rmcp::service::ServiceExt;
use rmcp::transport::IntoTransport;
use rmcp::{RoleClient, ServiceError};
use serde::Serialize;
use std::process::Command as StdCommand;

/// The identity crabify presents to rea during the MCP handshake.
pub const CRABIFY_CLIENT_NAME: &str = "crabify";

const NODE_MIN_MAJOR: u64 = 22;

/// The Node toolchain probe result, with the resolved binary path when found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NodeInfo {
    /// The reported Node version, with any leading `v` removed.
    pub version: String,
    /// The absolute binary path, when the tool was resolved from `PATH`.
    pub path: Option<String>,
}

/// The rea CLI probe result, with the resolved binary path when found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReaInfo {
    /// The reported rea version.
    pub version: String,
    /// The absolute binary path, when the tool was resolved from `PATH`.
    pub path: Option<String>,
}

/// The result of one MCP handshake against rea: the server version and the
/// tools it advertises.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpProbe {
    /// The server version reported during the MCP handshake.
    pub version: String,
    /// The tool names from `tools/list`.
    pub tools: Vec<String>,
}

/// A tool probe: `Found` carries the details, `NotFound` records that the
/// tool is not installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe<T> {
    /// The tool is installed and answered its version probe.
    Found(T),
    /// The tool is not installed or did not answer.
    NotFound,
}

impl<T> Probe<T> {
    /// The probe payload, when the tool was found.
    pub fn found(&self) -> Option<&T> {
        match self {
            Self::Found(info) => Some(info),
            Self::NotFound => None,
        }
    }
}

/// An engine failure: the process could not spawn, or the MCP protocol
/// exchange failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// The rea or Node process could not be spawned or resolved.
    Spawn(String),
    /// The MCP handshake or a protocol request failed.
    Protocol(String),
}

/// The seam crabify talks to for every rea interaction. Tests inject fakes;
/// the process adapter is [`RealEngine`].
pub trait Engine {
    /// Probe the Node tool host.
    fn node(&self) -> Probe<NodeInfo>;
    /// Probe the rea CLI.
    fn rea(&self) -> Probe<ReaInfo>;
    /// Probe rea over MCP.
    ///
    /// # Errors
    /// Returns [`EngineError`] when the MCP server cannot be spawned or the
    /// protocol exchange fails.
    fn mcp_probe(&self) -> Result<McpProbe, EngineError>;
}

/// Whether `version` satisfies the supported rea range `>=REA_MIN_INCLUSIVE,<REA_MAX_EXCLUSIVE`.
#[must_use]
pub fn version_in_supported_range(version: &str) -> bool {
    let Some(triple) = parse_version_triple(version) else {
        return false;
    };
    let Some(minimum) = parse_version_triple(rea_pin::REA_MIN_INCLUSIVE) else {
        return false;
    };
    let Some(maximum) = parse_version_triple(rea_pin::REA_MAX_EXCLUSIVE) else {
        return false;
    };
    triple >= minimum && triple < maximum
}

/// Whether `version` satisfies the Node 22+ requirement.
#[must_use]
pub fn check_node_version(version: &str) -> Option<(u64, u64, u64)> {
    parse_version_triple(version).filter(|&(major, _, _)| major >= NODE_MIN_MAJOR)
}

fn parse_version_triple(version: &str) -> Option<(u64, u64, u64)> {
    let trimmed = version.trim().trim_start_matches('v');
    let core = trimmed.split(['-', '+', ' ']).next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub(crate) fn probe_process_version(program: &str, arguments: &[&str]) -> Probe<(String, String)> {
    let Ok(path) = std::env::var("PATH") else {
        return Probe::NotFound;
    };
    let Some(binary) = resolve_on_path(&path, program) else {
        return Probe::NotFound;
    };
    let output = StdCommand::new(&binary).args(arguments).output();
    match output {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let line = stdout.lines().next().unwrap_or("").trim().to_owned();
            if line.is_empty() {
                Probe::NotFound
            } else {
                Probe::Found((line, binary.display().to_string()))
            }
        }
        _ => Probe::NotFound,
    }
}

fn resolve_on_path(path_value: &str, program: &str) -> Option<std::path::PathBuf> {
    for directory in path_value.split(':') {
        if directory.is_empty() {
            continue;
        }
        let candidate = std::path::Path::new(directory).join(program);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable_file(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(path) {
        Ok(meta) => meta.is_file() && meta.permissions().mode() & 0o111 != 0,
        Err(_) => false,
    }
}

fn version_from_output(output: &str) -> String {
    let trimmed = output.trim().trim_start_matches('v');
    trimmed
        .split([' ', '-', '+'])
        .next()
        .unwrap_or(trimmed)
        .to_owned()
}

/// The process adapter: resolves rea and Node on `PATH`, spawns rea's MCP
/// server as a child process, and falls back to the rea CLI.
#[derive(Debug, Clone, Copy)]
pub struct RealEngine;

impl Engine for RealEngine {
    fn node(&self) -> Probe<NodeInfo> {
        match probe_process_version("node", &["--version"]) {
            Probe::Found((version, path)) => Probe::Found(NodeInfo {
                version: version_from_output(&version),
                path: Some(path),
            }),
            Probe::NotFound => Probe::NotFound,
        }
    }

    fn rea(&self) -> Probe<ReaInfo> {
        match probe_process_version("rea", &["--version"]) {
            Probe::Found((version, path)) => Probe::Found(ReaInfo {
                version: version_from_output(&version),
                path: Some(path),
            }),
            Probe::NotFound => Probe::NotFound,
        }
    }

    /// # Errors
    /// Returns [`EngineError::Spawn`] when the rea MCP server cannot be
    /// resolved or spawned, and [`EngineError::Protocol`] when the MCP
    /// handshake or `tools/list` fails.
    fn mcp_probe(&self) -> Result<McpProbe, EngineError> {
        let Ok(path) = std::env::var("PATH") else {
            return Err(EngineError::Spawn("PATH is not set".to_owned()));
        };
        let Some(binary) = resolve_on_path(&path, "rea") else {
            return Err(EngineError::Spawn("rea not found on PATH".to_owned()));
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| EngineError::Protocol(error.to_string()))?;
        runtime.block_on(async move {
            let mut command = tokio::process::Command::new(&binary);
            command.arg("mcp");
            let transport = rmcp::transport::TokioChildProcess::new(command)
                .map_err(|error| EngineError::Spawn(error.to_string()))?;
            probe_mcp_transport(transport).await
        })
    }
}

/// Run one MCP client handshake over an established byte stream and collect
/// the server version and tool list.
///
/// # Errors
/// Returns [`EngineError::Protocol`] when the handshake, `tools/list`, or the
/// server version report fails.
pub async fn probe_mcp_transport<S, E, A>(io: S) -> Result<McpProbe, EngineError>
where
    S: IntoTransport<RoleClient, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let config = ClientConfig::new(
        ClientCapabilities::default(),
        Implementation::new(CRABIFY_CLIENT_NAME, env!("CARGO_PKG_VERSION")),
    );
    let running = config
        .serve(io)
        .await
        .map_err(|error| EngineError::Protocol(error.to_string()))?;
    let peer = running.peer();
    let probed = mcp_probe_from_peer(peer).await;
    let _ = running.cancel().await;
    probed
}

async fn mcp_probe_from_peer(
    peer: &rmcp::service::Peer<RoleClient>,
) -> Result<McpProbe, EngineError> {
    let tools = peer
        .list_all_tools()
        .await
        .map_err(|error: ServiceError| EngineError::Protocol(error.to_string()))?;
    let version = match peer.peer_info() {
        Some(info) => info
            .server_info
            .as_ref()
            .map(|server| server.version.clone()),
        None => None,
    }
    .ok_or_else(|| EngineError::Protocol("the server did not report its version".to_owned()))?;
    Ok(McpProbe {
        version,
        tools: tools
            .into_iter()
            .map(|tool| tool.name.to_string())
            .collect(),
    })
}
