//! # ontos-wf-itom-opentext-sa
//!
//! Product-fndn crate for **OpenText Server Automation** (SA) — the
//! classic Opsware core (HP SA → Micro Focus SA → OpenText SA, now a
//! module of OpenText Automation Center): OS provisioning, security patch
//! management, audit and compliance, configuration management, script
//! execution and centralised access across Windows, Linux and UNIX.
//!
//! The objects a migration needs: managed SERVERS and device groups, the
//! policies (software, patch, audit), SCRIPTS (server scripts / OGSH), and
//! JOBS — their definitions, schedules and runs — which become wfty/wfen
//! workflows. REST under `rest/` on the SA core (the paths below follow
//! the SA REST API's resource names and must be confirmed against the
//! target release; the SOAP web-services API is not modelled). Auth:
//! HTTP Basic.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// The server's base URL (e.g. `https://server.example.com`).
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Limit discovery to one SA facility (core site). None = every facility.
    #[serde(default)]
    pub facility: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Server, DeviceGroup, Facility, SoftwarePolicy, PatchPolicy, AuditPolicy, Script, Job, JobSchedule, Customer,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Server, Self::DeviceGroup, Self::Facility, Self::SoftwarePolicy, Self::PatchPolicy, Self::AuditPolicy, Self::Script, Self::Job, Self::JobSchedule, Self::Customer,
    ];

    /// The collection's path under the base URL.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Server => "rest/servers",
            Self::DeviceGroup => "rest/devicegroups",
            Self::Facility => "rest/facilities",
            Self::SoftwarePolicy => "rest/softwarepolicies",
            Self::PatchPolicy => "rest/patchpolicies",
            Self::AuditPolicy => "rest/auditpolicies",
            Self::Script => "rest/serverscripts",
            Self::Job => "rest/jobs",
            Self::JobSchedule => "rest/jobschedules",
            Self::Customer => "rest/customers",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Server => Some("Server"),
            Self::DeviceGroup => Some("Group"),
            Self::Facility => Some("Site"),
            Self::SoftwarePolicy => Some("Policy"),
            Self::PatchPolicy => Some("Policy"),
            Self::AuditPolicy => Some("Policy"),
            Self::Script => Some("Script"),
            Self::Job => Some("Run"),
            Self::JobSchedule => Some("Schedule"),
            Self::Customer => Some("Tenant"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("opentext-sa transport: {0}")]
    Transport(String),
    #[error("opentext-sa http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("opentext-sa auth rejected: {0}")]
    AuthRejected(String),
    #[error("opentext-sa payload decode: {0}")]
    DecodeFailed(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-itom-opentext-sa",
    category: "wf",
    vendor: "opentext-sa",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_covers_every_type() {
        assert_eq!(ObjectType::ALL.len(), 10);
    }
    #[test]
    fn defaults_hold() {
        assert_eq!(default_timeout_secs(), 30);
    }
    /// a deleted match arm or a blanked return fails here, not as a wrong
    /// REST call downstream
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Server.rest_path(), "rest/servers");
        assert_eq!(ObjectType::Server.asset_kind(), Some("Server"));
        assert_eq!(ObjectType::DeviceGroup.rest_path(), "rest/devicegroups");
        assert_eq!(ObjectType::DeviceGroup.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Facility.rest_path(), "rest/facilities");
        assert_eq!(ObjectType::Facility.asset_kind(), Some("Site"));
        assert_eq!(ObjectType::SoftwarePolicy.rest_path(), "rest/softwarepolicies");
        assert_eq!(ObjectType::SoftwarePolicy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::PatchPolicy.rest_path(), "rest/patchpolicies");
        assert_eq!(ObjectType::PatchPolicy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::AuditPolicy.rest_path(), "rest/auditpolicies");
        assert_eq!(ObjectType::AuditPolicy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::Script.rest_path(), "rest/serverscripts");
        assert_eq!(ObjectType::Script.asset_kind(), Some("Script"));
        assert_eq!(ObjectType::Job.rest_path(), "rest/jobs");
        assert_eq!(ObjectType::Job.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::JobSchedule.rest_path(), "rest/jobschedules");
        assert_eq!(ObjectType::JobSchedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Customer.rest_path(), "rest/customers");
        assert_eq!(ObjectType::Customer.asset_kind(), Some("Tenant"));
    }
}
