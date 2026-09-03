//! # product-aws-mwaa
//!
//! Vendor-fndn crate for **Amazon Managed Workflows for Apache
//! Airflow (MWAA)** — AWS's managed Airflow service. Same two-layer
//! pattern as Astro / Cloud Composer:
//!
//! 1. **MWAA control plane** at
//!    `https://airflow.<region>.amazonaws.com/...` — enumerates MWAA
//!    environments + tags + their `WebserverUrl`.
//! 2. **Per-environment Airflow REST** — every MWAA env runs the
//!    standard Airflow webserver under a CLI-issued web token.
//!    Delegate to `disc-lib-systems-wf-dag-airflow`.
//!
//! Auth: AWS SigV4 with IAM credentials. `HttpServiceAuth` doesn't
//! natively model SigV4 yet — the discoverer adapter is expected to
//! sign the request out-of-band; the credential carrier here is
//! the canonical `HttpServiceAuth::ApiKey { key }` (interpreted as
//! "use the ambient AWS credential chain when key is empty, else use
//! `AKID:secret` colon-separated"). Bearer mode is unsupported.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// AWS region (e.g. `us-east-1`, `eu-central-1`).
    pub region: String,
    /// AWS account id — optional, derived from STS if missing.
    #[serde(default)]
    pub account_id: Option<String>,
    /// Optional MWAA environment name to scope discovery. Empty =
    /// enumerate all environments in the region.
    #[serde(default)]
    pub environment_name: Option<String>,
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
    /// MWAA environment row.
    Environment,
    /// CLI authentication token bound to an environment (issuance event).
    CliToken,
    /// Web-login token (issuance event).
    WebLoginToken,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Environment, Self::CliToken, Self::WebLoginToken,
    ];

    /// MWAA control-plane action name (POST to the regional MWAA
    /// endpoint with X-Amz-Target = "Mwaa.<Action>").
    pub fn action_name(&self) -> &'static str {
        match self {
            Self::Environment   => "ListEnvironments",
            Self::CliToken      => "CreateCliToken",
            Self::WebLoginToken => "CreateWebLoginToken",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Environment   => Some("Definition"),
            Self::CliToken      => Some("Identity"),
            Self::WebLoginToken => Some("Identity"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("mwaa transport: {0}")] Transport(String),
    #[error("mwaa http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("mwaa auth rejected: {0}")] AuthRejected(String),
    #[error("mwaa sigv4 sign failed: {0}")] SigV4Failed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-aws-mwaa",
    category: "wf",
    vendor: "aws-mwaa",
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
        assert_eq!(ObjectType::Environment.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::CliToken.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::WebLoginToken.asset_kind(), Some("Identity"));
    }
}
