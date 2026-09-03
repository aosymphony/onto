//! # product-pega-rpa
//!
//! Vendor: Pegasystems. Pega Robotic Automation is the RPA component
//! of Pega Platform (originated as OpenSpan, acquired 2016, now
//! folded into Pega Infinity). The BPM/case-management surface lives
//! in the sibling `bpms/pega` crate — keep them distinct since the
//! object models, deployment topology, and customer audiences differ.
//!
//! REST API: Pega Application API at `<base>/prweb/api/v1/...`. Auth:
//! Basic or OAuth2 client-credentials (Pega 8.x+ deployments
//! generally prefer the OAuth2 flow with a registered API client).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Pega instance URL, e.g. `https://pega.example.com`.
    /// The crate appends `/prweb/api/v1/...` itself.
    pub base_url: String,
    /// Optional Pega application alias to scope reads.
    #[serde(default)]
    pub application: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// Pega-RPA robotic-process definition (an "automation").
    RoboticProcess,
    /// Activity bound to a robotic process.
    Activity,
    /// Agent-schedule definition.
    AgentSchedule,
    /// Robot (Pega's term for the executor instance).
    Robot,
    /// Workgroup (assignment of robots to processes).
    Workgroup,
    /// Resource — credentials, connection definitions.
    Resource,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::RoboticProcess, Self::Activity, Self::AgentSchedule,
        Self::Robot, Self::Workgroup, Self::Resource,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::RoboticProcess => Some("Definition"),
            Self::Activity       => Some("Task"),
            Self::AgentSchedule  => Some("Calendar"),
            Self::Robot          => Some("Agent"),
            Self::Workgroup      => Some("NodeGroup"),
            Self::Resource       => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")] Transport(String),
    #[error("http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("auth: {0}")] Auth(String),
    #[error("schema: {0}")] Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-rpa-pega-rpa",
    category: "rpa",
    vendor: "pega-rpa",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: u64 = 30;
        assert_eq!(default_timeout_secs(), expect);
    }
}

#[cfg(test)]
mod mapping_pins {
    //! Pin the per-variant mappings: a deleted match arm or a
    //! blanked return must fail here, not surface as a wrong
    //! REST call or a missing asset kind downstream.
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::RoboticProcess.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Activity.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::AgentSchedule.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Robot.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::Workgroup.asset_kind(), Some("NodeGroup"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Connection"));
    }
}
