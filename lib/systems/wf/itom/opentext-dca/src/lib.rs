//! # ontos-wf-itom-opentext-dca
//!
//! Product-fndn crate for **OpenText Data Center Automation** (DCA; the
//! SaaS variant is OpenText Core Automation Center Premium, still called
//! "DCA Premium"). DCA sits on top of Server Automation and manages
//! compliance and vulnerability risk across the data centre: resources,
//! compliance policies and their results, VULNERABILITIES with CVE data,
//! the patch dashboard, and REMEDIATION runs measured against SLOs.
//!
//! REST under `dca/api/` (resource names as in the DCA REST reference; to
//! be confirmed against the target release). Auth: HTTP Basic or a
//! Bearer token.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// The server's base URL (e.g. `https://server.example.com`).
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// The DCA tenant (DCA Premium). None = the account's default.
    #[serde(default)]
    pub tenant: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Resource, ResourceGroup, CompliancePolicy, ComplianceResult, Vulnerability, Remediation, RemediationSchedule, Slo,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Resource, Self::ResourceGroup, Self::CompliancePolicy, Self::ComplianceResult, Self::Vulnerability, Self::Remediation, Self::RemediationSchedule, Self::Slo,
    ];

    /// The collection's path under the base URL.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Resource => "dca/api/resources",
            Self::ResourceGroup => "dca/api/resource-groups",
            Self::CompliancePolicy => "dca/api/compliance/policies",
            Self::ComplianceResult => "dca/api/compliance/results",
            Self::Vulnerability => "dca/api/vulnerabilities",
            Self::Remediation => "dca/api/remediations",
            Self::RemediationSchedule => "dca/api/remediation-schedules",
            Self::Slo => "dca/api/slos",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Resource => Some("Server"),
            Self::ResourceGroup => Some("Group"),
            Self::CompliancePolicy => Some("Policy"),
            Self::ComplianceResult => Some("Run"),
            Self::Vulnerability => Some("Definition"),
            Self::Remediation => Some("Run"),
            Self::RemediationSchedule => Some("Schedule"),
            Self::Slo => Some("Policy"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("opentext-dca transport: {0}")]
    Transport(String),
    #[error("opentext-dca http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("opentext-dca auth rejected: {0}")]
    AuthRejected(String),
    #[error("opentext-dca payload decode: {0}")]
    DecodeFailed(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-itom-opentext-dca",
    category: "wf",
    vendor: "opentext-dca",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_covers_every_type() {
        assert_eq!(ObjectType::ALL.len(), 8);
    }
    #[test]
    fn defaults_hold() {
        assert_eq!(default_timeout_secs(), 30);
    }
    /// a deleted match arm or a blanked return fails here, not as a wrong
    /// REST call downstream
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Resource.rest_path(), "dca/api/resources");
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Server"));
        assert_eq!(ObjectType::ResourceGroup.rest_path(), "dca/api/resource-groups");
        assert_eq!(ObjectType::ResourceGroup.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::CompliancePolicy.rest_path(), "dca/api/compliance/policies");
        assert_eq!(ObjectType::CompliancePolicy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::ComplianceResult.rest_path(), "dca/api/compliance/results");
        assert_eq!(ObjectType::ComplianceResult.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Vulnerability.rest_path(), "dca/api/vulnerabilities");
        assert_eq!(ObjectType::Vulnerability.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Remediation.rest_path(), "dca/api/remediations");
        assert_eq!(ObjectType::Remediation.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::RemediationSchedule.rest_path(), "dca/api/remediation-schedules");
        assert_eq!(ObjectType::RemediationSchedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Slo.rest_path(), "dca/api/slos");
        assert_eq!(ObjectType::Slo.asset_kind(), Some("Policy"));
    }
}
