//! # vendor-autosys
//!
//! Vendor-fndn crate for **CA / Broadcom AutoSys Workload
//! Automation (AWA)** — JIL-based job-scheduling platform with a
//! Workload Automation Edge REST API.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,                  // WAE REST base
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    pub instance_id: Option<String>,       // AutoSys instance (e.g., "ACE")
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default)]
    pub jil_source: JilSource,
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum JilSource {
    /// Call `autorep -J ALL` via a remote agent (shell runner).
    Autorep,
    /// Fetch JIL via the WAE REST API.
    #[default]
    RestApi,
    /// Read a pre-exported JIL file (offline discovery).
    OfflineFile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Job, BoxJob, Machine, GlobalVariable, Resource, Calendar,
    Application, Monitor, FileWatcher,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Job, Self::BoxJob, Self::Machine, Self::GlobalVariable,
        Self::Resource, Self::Calendar, Self::Application,
        Self::Monitor, Self::FileWatcher,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Job            => "waae/rest/v1/job",
            Self::BoxJob         => "waae/rest/v1/box",
            Self::Machine        => "waae/rest/v1/machine",
            Self::GlobalVariable => "waae/rest/v1/globals",
            Self::Resource       => "waae/rest/v1/resource",
            Self::Calendar       => "waae/rest/v1/calendar",
            Self::Application    => "waae/rest/v1/application",
            Self::Monitor        => "waae/rest/v1/monitor",
            Self::FileWatcher    => "waae/rest/v1/filewatcher",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Job                                          => Some("Task"),
            Self::BoxJob                                       => Some("Definition"),
            Self::Machine | Self::Resource | Self::Application => Some("Resource"),
            Self::GlobalVariable                               => Some("Variable"),
            Self::Calendar                                     => Some("Calendar"),
            Self::Monitor | Self::FileWatcher                  => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("autosys transport: {0}")] Transport(String),
    #[error("autosys http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("autosys auth rejected: {0}")] AuthRejected(String),
    #[error("autosys jil parse: {0}")] JilParseFailed(String),
    #[error("autosys payload decode: {0}")] DecodeFailed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-autosys",
    category: "wf",
    vendor: "autosys",
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Migratable, fnas_asset::KnownCapability::Schedulable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Migrate, fnas_asset::KnownAction::Schedule, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
