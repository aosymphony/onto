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

pub use asif_entity::HttpServiceAuth as Auth;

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
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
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
        assert_eq!(ObjectType::Flow.rest_path(), "api/flows");
        assert_eq!(ObjectType::Deployment.rest_path(), "api/deployments");
        assert_eq!(ObjectType::FlowRun.rest_path(), "api/flow_runs");
        assert_eq!(ObjectType::WorkPool.rest_path(), "api/work_pools");
        assert_eq!(ObjectType::WorkQueue.rest_path(), "api/work_queues");
        assert_eq!(ObjectType::Block.rest_path(), "api/block_documents");
        assert_eq!(ObjectType::ConcurrencyLimit.rest_path(), "api/concurrency_limits");
        assert_eq!(ObjectType::Variable.rest_path(), "api/variables");
        assert_eq!(ObjectType::Flow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Deployment.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::FlowRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::WorkPool.asset_kind(), Some("Queue"));
        assert_eq!(ObjectType::WorkQueue.asset_kind(), Some("Queue"));
        assert_eq!(ObjectType::Block.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::ConcurrencyLimit.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Variable"));
    }
}
