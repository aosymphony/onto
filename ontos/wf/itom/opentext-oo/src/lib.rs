//! # vendor-opentext-oo
//!
//! Vendor-fndn crate for **OpenText Operations Orchestration
//! (OO)** — workflow / runbook automation product (formerly HP OO →
//! Micro Focus OO → OpenText OO). Flows are authored in Studio,
//! published to a Central server, and executed by RAS workers.
//! REST API at `/oo/rest/v2/*`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// OO Central base URL (e.g. `https://oo-central.example.com:8443`).
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// OO domain / partition. None = default partition.
    pub domain: Option<String>,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Flow, Step, Transition, Operation, RasWorker,
    Schedule, Run, SystemProperty, Trigger,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Flow, Self::Step, Self::Transition, Self::Operation,
        Self::RasWorker, Self::Schedule, Self::Run,
        Self::SystemProperty, Self::Trigger,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Flow           => "oo/rest/v2/flows",
            Self::Step           => "oo/rest/v2/steps",
            Self::Transition     => "oo/rest/v2/transitions",
            Self::Operation      => "oo/rest/v2/operations",
            Self::RasWorker      => "oo/rest/v2/workers",
            Self::Schedule       => "oo/rest/v2/schedules",
            Self::Run            => "oo/rest/v2/executions",
            Self::SystemProperty => "oo/rest/v2/system-properties",
            Self::Trigger        => "oo/rest/v2/triggers",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Flow           => Some("Definition"),
            Self::Step           => Some("Task"),
            Self::Transition     => Some("Connection"),
            Self::Operation      => Some("Task"),
            Self::RasWorker      => Some("Resource"),
            Self::Schedule       => Some("Schedule"),
            Self::Run            => Some("Run"),
            Self::SystemProperty => Some("Variable"),
            Self::Trigger        => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("opentext-oo transport: {0}")] Transport(String),
    #[error("opentext-oo http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("opentext-oo auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-itom-opentext-oo",
    category: "wf",
    vendor: "opentext-oo",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Schedulable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Schedule, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
