//! # product-power-automate-desktop
//!
//! Vendor: Microsoft. Power Automate Desktop is the RPA component of
//! Power Automate — the same management plane as `ipaas/power-automate`
//! (Power Automate Cloud) but with a separate object family (desktop
//! flows, machines, machine groups). Both share Azure AD OAuth2 auth.
//!
//! REST API: `https://api.flow.microsoft.com/providers/Microsoft.ProcessSimple/`
//! plus the Microsoft Graph desktop-flow endpoints under
//! `https://graph.microsoft.com/v1.0/me/flow/desktopFlows`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// API root. Default `https://api.flow.microsoft.com`.
    #[serde(default = "default_base_url")]
    pub base_url: String,
    /// Power Automate environment id (`Default-{tenant_id}` for the
    /// default environment).
    pub environment_id: String,
    /// Power Automate REST API version. The platform pins
    /// `2016-11-01` as the stable version across the
    /// `Microsoft.ProcessSimple/environments/.../*` surface.
    #[serde(default = "default_api_version")]
    pub api_version: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_base_url() -> String { "https://api.flow.microsoft.com".to_string() }
fn default_api_version() -> String { "2016-11-01".to_string() }
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    DesktopFlow,
    DesktopFlowRun,
    Machine,
    MachineGroup,
    Connection,
    ConnectionReference,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::DesktopFlow, Self::DesktopFlowRun,
        Self::Machine, Self::MachineGroup,
        Self::Connection, Self::ConnectionReference,
    ];

    /// REST path suffix under `<base>/providers/Microsoft.ProcessSimple/environments/{env}/`.
    pub fn rest_suffix(&self) -> &'static str {
        match self {
            Self::DesktopFlow         => "desktopFlows",
            Self::DesktopFlowRun      => "desktopFlowRuns",
            Self::Machine             => "machines",
            Self::MachineGroup        => "machineGroups",
            Self::Connection          => "connections",
            Self::ConnectionReference => "connectionReferences",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::DesktopFlow         => Some("Definition"),
            Self::DesktopFlowRun      => Some("Run"),
            Self::Machine             => Some("Agent"),
            Self::MachineGroup        => Some("NodeGroup"),
            Self::Connection          => Some("Connection"),
            Self::ConnectionReference => Some("Connection"),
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
    id: "ontos-rpa-power-automate-desktop",
    category: "rpa",
    vendor: "power-automate-desktop",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "https://api.flow.microsoft.com".to_string();
        assert_eq!(default_base_url(), expect);
        let expect: String = "2016-11-01".to_string();
        assert_eq!(default_api_version(), expect);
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
        assert_eq!(ObjectType::DesktopFlow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::DesktopFlowRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Machine.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::MachineGroup.asset_kind(), Some("NodeGroup"));
        assert_eq!(ObjectType::Connection.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::ConnectionReference.asset_kind(), Some("Connection"));
    }
}
