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

pub use fndn_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
