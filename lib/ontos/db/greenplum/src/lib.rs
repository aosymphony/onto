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
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Emittable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Emit, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
