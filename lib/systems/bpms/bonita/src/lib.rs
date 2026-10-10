//! # product-bonita
//!
//! Vendor: Bonitasoft. Bonita is the major open-source BPM suite —
//! process designer + execution engine + UI builder, deployed
//! either as Bonita Runtime (self-hosted) or Bonita Cloud.
//!
//! REST API: `<base>/bonita/API/...` with per-resource paths like
//! `bpm/process`, `bpm/case`, `identity/user`. Auth: cookie-based
//! session (POST `/bonita/loginservice` with form-encoded credentials,
//! then send the `JSESSIONID` cookie + the `X-Bonita-API-Token`
//! header on subsequent calls). Modelled here as `HttpServiceAuth`
//! variants; the discoverer is expected to manage the cookie/CSRF
//! flow.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// Bonita multi-tenant tenant id — empty = default tenant.
    #[serde(default)]
    pub tenant: Option<String>,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Process,
    Case,
    Task,
    User,
    Role,
    Group,
    Organization,
    Application,
    Form,
    Connector,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Process, Self::Case, Self::Task,
        Self::User, Self::Role, Self::Group, Self::Organization,
        Self::Application, Self::Form, Self::Connector,
    ];

    /// Path under `<base>/bonita/API/`.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Process      => "bpm/process",
            Self::Case         => "bpm/case",
            Self::Task         => "bpm/humanTask",
            Self::User         => "identity/user",
            Self::Role         => "identity/role",
            Self::Group        => "identity/group",
            Self::Organization => "identity/membership",
            Self::Application  => "living/application",
            Self::Form         => "form/mapping",
            Self::Connector    => "bpm/connectorInstance",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Process      => Some("Definition"),
            Self::Case         => Some("Run"),
            Self::Task         => Some("Task"),
            Self::User         => Some("Identity"),
            Self::Role         => Some("Identity"),
            Self::Group        => Some("Identity"),
            Self::Organization => Some("Scope"),
            Self::Application  => Some("Definition"),
            Self::Form         => Some("Task"),
            Self::Connector    => Some("Connection"),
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
    id: "ontos-bpms-bonita",
    category: "bpms",
    vendor: "bonita",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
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
        let expect: u32 = 100;
        assert_eq!(default_page_size(), expect);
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
        assert_eq!(ObjectType::Process.rest_path(), "bpm/process");
        assert_eq!(ObjectType::Case.rest_path(), "bpm/case");
        assert_eq!(ObjectType::Task.rest_path(), "bpm/humanTask");
        assert_eq!(ObjectType::User.rest_path(), "identity/user");
        assert_eq!(ObjectType::Role.rest_path(), "identity/role");
        assert_eq!(ObjectType::Group.rest_path(), "identity/group");
        assert_eq!(ObjectType::Organization.rest_path(), "identity/membership");
        assert_eq!(ObjectType::Application.rest_path(), "living/application");
        assert_eq!(ObjectType::Form.rest_path(), "form/mapping");
        assert_eq!(ObjectType::Connector.rest_path(), "bpm/connectorInstance");
        assert_eq!(ObjectType::Process.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Case.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Task.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::User.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Role.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Group.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Organization.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::Application.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Form.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Connector.asset_kind(), Some("Connection"));
    }
}
