//! # product-prefect
//!
//! Vendor-fndn crate for **Prefect** (Prefect Technologies) —
//! Python-native workflow orchestrator. Major Airflow alternative.
//!
//! REST API base: `<api-url>/api/...`. Prefect Cloud uses
//! `https://api.prefect.cloud/api/accounts/{account}/workspaces/{workspace}`;
//! self-hosted Prefect Server uses `https://<host>/api`. Auth is
//! Bearer (Prefect Cloud API key) — `HttpServiceAuth::OAuth2` with
//! `access_token` set.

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
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Flow, Deployment, FlowRun, WorkPool, WorkQueue,
    Block, ConcurrencyLimit, Variable,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Flow, Self::Deployment, Self::FlowRun,
        Self::WorkPool, Self::WorkQueue,
        Self::Block, Self::ConcurrencyLimit, Self::Variable,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Flow              => "api/flows",
            Self::Deployment        => "api/deployments",
            Self::FlowRun           => "api/flow_runs",
            Self::WorkPool          => "api/work_pools",
            Self::WorkQueue         => "api/work_queues",
            // Prefect distinguishes block *types* / *schemas* from
            // configured *block documents*; the discoverable asset
            // is the document (the operator-configured instance).
            Self::Block             => "api/block_documents",
            Self::ConcurrencyLimit  => "api/concurrency_limits",
            Self::Variable          => "api/variables",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Flow              => Some("Definition"),
            Self::Deployment        => Some("Definition"),
            Self::FlowRun           => Some("Run"),
            Self::WorkPool          => Some("Queue"),
            Self::WorkQueue         => Some("Queue"),
            Self::Block             => Some("Connection"),
            Self::ConcurrencyLimit  => Some("Policy"),
            Self::Variable          => Some("Variable"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("prefect transport: {0}")] Transport(String),
    #[error("prefect http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("prefect auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-prefect",
    category: "wf",
    vendor: "prefect",
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Migratable, fnas_asset::KnownCapability::Schedulable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Migrate, fnas_asset::KnownAction::Schedule, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
