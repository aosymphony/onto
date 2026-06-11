//! # product-dagster
//!
//! Vendor-fndn crate for **Dagster** (Dagster Labs) — Python
//! data orchestrator with an asset-centric model that's grown fast
//! in data-platform deployments.
//!
//! API surface is **GraphQL** at `<base>/graphql` — a single endpoint
//! and discriminated queries instead of REST resource paths. The
//! `ObjectType` variants here describe the *concept* a query
//! targets; the discoverer composes the matching GraphQL document.
//!
//! Auth: Dagster Cloud uses Bearer (`Dagster-Cloud-Api-Token` header
//! is also accepted but Bearer is canonical); self-hosted OSS is
//! often unauthenticated behind a VPN, with API-token mode opt-in.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// e.g. `https://dagster.example.com` (the GraphQL endpoint
    /// lives at `<base>/graphql`).
    pub base_url: String,
    /// Dagster Cloud deployment / workspace identifier — optional;
    /// only relevant when Dagster Cloud's multi-deployment topology
    /// is in use.
    #[serde(default)]
    pub deployment: Option<String>,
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
    /// Software-defined asset — the central Dagster concept.
    Asset,
    /// Quality/freshness check bound to an asset.
    AssetCheck,
    /// Materialisation pipeline.
    Job,
    /// Run instance of a job.
    Run,
    /// Time-based job trigger.
    Schedule,
    /// Event-based job trigger.
    Sensor,
    /// Code location (= former "repository") — a Dagster project bundle.
    CodeLocation,
    /// Named resource (DB connection, S3 handle, …).
    Resource,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Asset, Self::AssetCheck, Self::Job, Self::Run,
        Self::Schedule, Self::Sensor, Self::CodeLocation, Self::Resource,
    ];

    /// GraphQL root field name used to query this resource.
    pub fn graphql_root(&self) -> &'static str {
        match self {
            Self::Asset        => "assetNodes",
            Self::AssetCheck   => "assetChecksOrError",
            Self::Job          => "pipelinesOrError",
            Self::Run          => "runsOrError",
            Self::Schedule     => "schedulesOrError",
            Self::Sensor       => "sensorsOrError",
            Self::CodeLocation => "workspaceOrError",
            Self::Resource     => "topLevelResourcesOrError",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Asset        => Some("Definition"),
            Self::AssetCheck   => Some("Policy"),
            Self::Job          => Some("Definition"),
            Self::Run          => Some("Run"),
            Self::Schedule     => Some("Calendar"),
            Self::Sensor       => Some("Event"),
            Self::CodeLocation => Some("Group"),
            Self::Resource     => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("dagster transport: {0}")] Transport(String),
    #[error("dagster http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("dagster auth rejected: {0}")] AuthRejected(String),
    #[error("dagster graphql error: {0}")] GraphqlError(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-dagster",
    category: "wf",
    vendor: "dagster",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Schedulable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Schedule, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
