//! Shared fake engine for ticket 03 integration tests.

use crabify::engine::rea_pin::REA_PIN;
use crabify::engine::{Engine, EngineError, McpProbe, NodeInfo, Probe, ReaInfo};

#[allow(dead_code)]
pub struct FakeEngine {
    pub rea: Probe<ReaInfo>,
    pub node: Probe<NodeInfo>,
    pub mcp: Result<McpProbe, EngineError>,
}

#[allow(dead_code)]
impl FakeEngine {
    pub fn available() -> Self {
        Self {
            rea: Probe::Found(ReaInfo {
                version: REA_PIN.to_owned(),
                path: Some("rea".to_owned()),
            }),
            node: Probe::Found(NodeInfo {
                version: "26.0.0".to_owned(),
                path: Some("node".to_owned()),
            }),
            mcp: Ok(McpProbe {
                version: REA_PIN.to_owned(),
                tools: vec!["capture_process".to_owned()],
            }),
        }
    }

    pub fn missing_rea() -> Self {
        Self {
            rea: Probe::NotFound,
            ..Self::available()
        }
    }

    pub fn node_version(mut self, version: &str) -> Self {
        self.node = Probe::Found(NodeInfo {
            version: version.to_owned(),
            path: Some("node".to_owned()),
        });
        self
    }

    pub fn missing_node(mut self) -> Self {
        self.node = Probe::NotFound;
        self
    }

    pub fn with_mcp(mut self, mcp: Result<McpProbe, EngineError>) -> Self {
        self.mcp = mcp;
        self
    }
}

impl Engine for FakeEngine {
    fn node(&self) -> Probe<NodeInfo> {
        self.node.clone()
    }

    fn rea(&self) -> Probe<ReaInfo> {
        self.rea.clone()
    }

    fn mcp_probe(&self) -> Result<McpProbe, EngineError> {
        self.mcp.clone()
    }
}
