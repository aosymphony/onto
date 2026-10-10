//! # product-greenplum
//!
//! Vendor: Broadcom (originally Pivotal, then VMware Tanzu).
//! Product-fndn crate for **Greenplum** — MPP analytics
//! database derived from Postgres. Distinct product from
//! [`product-postgres`] because backup is `gpbackup` (parallel
//! per-segment), not `pg_dump`; segment topology and parallelism
//! are first-class.
//!
//! Connection identity is the coordinator (host + port + user);
//! the segment hosts are discovered from the coordinator at
//! backup time. Default user `gpadmin` matches the Greenplum
//! superuser convention. Compression, scope (full / metadata-
//! only / data-only), and segment parallelism are backup-job
//! concerns and stay in the extractor's `GreenplumBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Coordinator host (default `localhost`).
    #[serde(default = "default_host")]
    pub host: String,
    /// Coordinator port (default 5432).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Postgres-style username (default `gpadmin`).
    #[serde(default = "default_user")]
    pub username: String,
    /// Password (PGPASSWORD env, never argv).
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
    /// Database to back up.
    pub database: String,
}

fn default_host() -> String {
    "localhost".into()
}

fn default_port() -> u16 {
    5432
}

fn default_user() -> String {
    "gpadmin".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("gpbackup failed ({phase}): exit={exit_code}, stderr={stderr}")]
    GpbackupFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("segment {segment_id}: {message}")]
    Segment { segment_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-greenplum",
    category: "db",
    vendor: "greenplum",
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
        let expect: String = "localhost".into();
        assert_eq!(default_host(), expect);
        let expect: u16 = 5432;
        assert_eq!(default_port(), expect);
        let expect: String = "gpadmin".into();
        assert_eq!(default_user(), expect);
    }
}
