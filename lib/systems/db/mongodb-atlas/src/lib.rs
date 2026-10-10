//! # product-mongodb-atlas
//!
//! Vendor: MongoDB Inc. Product-fndn crate for **MongoDB
//! Atlas** — the hosted DBaaS offering. Distinct product line
//! from on-prem [`product-mongodb`]: different control plane
//! (Atlas Admin API at `cloud.mongodb.com`), different auth
//! (API-key-pair digest or OAuth2 service account, NOT a Mongo
//! user), different identity (project-id + cluster-name, NOT a
//! `mongodb://` DSN).
//!
//! Same data plane (you can still hit a running cluster with
//! `mongosh` once Atlas hands you a connection string), but
//! discovery / backup / restore go through the cloud control
//! plane and that's what this crate models.
//!
//! Atlas for Government runs at `cloud.mongodbgov.com`; the
//! `base_url` field defaults to commercial Atlas but is
//! overridable.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Auth strategy for the Atlas Admin API. Atlas supports two
/// schemes: API key pairs (digest auth, the original) and OAuth2
/// service accounts (preferred for new projects since 2024).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// API key pair — digest auth. The private key is read from
    /// the named environment variable to keep it off-disk.
    ApiKey {
        public_key: String,
        private_key_env: String,
    },
    /// OAuth2 service account. The client secret is read from
    /// the named environment variable.
    ServiceAccount {
        client_id: String,
        client_secret_env: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Atlas Admin API base URL. Default `https://cloud.mongodb.com`.
    /// Override for Atlas for Government (`https://cloud.mongodbgov.com`)
    /// or for testing against mocks.
    #[serde(default = "default_base_url")]
    pub base_url: String,

    /// Atlas project (group) ID — the 24-hex-char identifier from
    /// the Atlas UI / `groupId` URL segment.
    pub project_id: String,
    /// Atlas cluster name within the project.
    pub cluster_name: String,

    /// Auth strategy.
    pub auth: Auth,
}

fn default_base_url() -> String {
    "https://cloud.mongodb.com".into()
}

impl Config {
    /// Compose the auth label for audit logs (does not leak
    /// secrets — only the public identifier).
    pub fn auth_label(&self) -> String {
        match &self.auth {
            Auth::ApiKey { public_key, .. } => format!("api_key:{public_key}"),
            Auth::ServiceAccount { client_id, .. } => format!("service_account:{client_id}"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Atlas Admin API returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("snapshot {snapshot_id} timed out after {elapsed_secs}s (last state: {state})")]
    SnapshotTimeout {
        snapshot_id: String,
        elapsed_secs: u64,
        state: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-mongodb-atlas",
    category: "db",
    vendor: "mongodb-atlas",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Emittable, asif_entity::KnownCapability::Protectable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Emit, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "https://cloud.mongodb.com".into();
        assert_eq!(default_base_url(), expect);
    }
}
