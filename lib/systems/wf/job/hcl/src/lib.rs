//! # vendor-hcl
//!
//! Vendor-fndn crate for **HCL Workload Automation** — HCL
//! Software's fork of the Tivoli Workload Scheduler codebase
//! (parallel to IBM IWA), so the object taxonomy mirrors IWA. The
//! REST API is served by the MDM on port 31116 by default.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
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
    JobStream, Job, JobStreamInstance, Workstation, Calendar,
    Resource, VariableTable, EventRule, Parameter, Prompt,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::JobStream, Self::Job, Self::JobStreamInstance,
        Self::Workstation, Self::Calendar, Self::Resource,
        Self::VariableTable, Self::EventRule, Self::Parameter, Self::Prompt,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::JobStream         => "model/jobstream",
            Self::Job               => "model/job",
            Self::JobStreamInstance => "plan/jobstream",
            Self::Workstation       => "model/workstation",
            Self::Calendar          => "model/calendar",
            Self::Resource          => "model/resource",
            Self::VariableTable     => "model/variabletable",
            Self::EventRule         => "model/eventrule",
            Self::Parameter         => "model/parameter",
            Self::Prompt            => "model/prompt",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::JobStream                       => Some("Definition"),
            Self::Job                             => Some("Task"),
            Self::JobStreamInstance               => Some("Run"),
            Self::Workstation | Self::Resource    => Some("Resource"),
            Self::Calendar                        => Some("Calendar"),
            Self::VariableTable | Self::Parameter => Some("Variable"),
            Self::EventRule | Self::Prompt        => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("hcl transport: {0}")] Transport(String),
    #[error("hcl http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("hcl auth rejected: {0}")] AuthRejected(String),
    #[error("hcl payload decode: {0}")] DecodeFailed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-hcl",
    category: "wf",
    vendor: "hcl",
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Migratable, fnas_asset::KnownCapability::Schedulable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Migrate, fnas_asset::KnownAction::Schedule, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
