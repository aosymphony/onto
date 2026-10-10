//! # product-edb-epas-biganimal
//!
//! Vendor: EnterpriseDB (EDB). Product-fndn crate for
//! **EDB BigAnimal** — EDB's managed-service offering of EPAS
//! (and community Postgres) on AWS / Azure / GCP. Distinct
//! fabric from on-prem [`product-edb-epas`]: same engine, very
//! different control plane.
//!
//! On-prem EPAS is operator-managed and backed up directly with
//! Barman / pg_basebackup against the instance. BigAnimal's
//! control plane runs Barman Cloud itself; the customer never
//! touches the underlying instance or backup tooling. The AO
//! integration triggers manual backups via the BigAnimal REST
//! API and audits the returned backup_id, mirroring the pattern
//! used by [`product-mongodb-atlas`].
//!
//! Identity is the BigAnimal portal URL + EDB project id +
//! cluster id (UUID); auth is a bearer token. Backup-job knobs
//! (kind: OnDemand vs VolumeSnapshot, curl path) stay in the
//! extractor's `BigAnimalBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Control-plane base URL. Default `https://portal.biganimal.com`;
    /// override for sovereign / dedicated deployments.
    #[serde(default = "default_portal_url")]
    pub portal_url: String,
    /// EDB project id that owns the cluster.
    pub project_id: String,
    /// BigAnimal cluster id (UUID).
    pub cluster_id: String,
    /// Bearer token for the BigAnimal REST API. Sent via
    /// `Authorization: Bearer …`.
    #[serde(default, skip_serializing)]
    pub auth_token: String,
}

fn default_portal_url() -> String {
    "https://portal.biganimal.com".into()
}

impl Config {
    /// REST endpoint for triggering a backup on this cluster.
    pub fn backup_endpoint(&self) -> String {
        format!(
            "{}/api/v3/projects/{}/clusters/{}/backups",
            self.portal_url.trim_end_matches('/'),
            self.project_id,
            self.cluster_id,
        )
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("BigAnimal returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-edb-epas-biganimal",
    category: "db",
    vendor: "edb-epas-biganimal",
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
        let expect: String = "https://portal.biganimal.com".into();
        assert_eq!(default_portal_url(), expect);
    }
}
