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

pub use iasf_entity::HttpServiceAuth as Auth;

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
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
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
        assert_eq!(ObjectType::Asset.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::AssetCheck.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Run.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Sensor.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::CodeLocation.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Connection"));
    }
}
