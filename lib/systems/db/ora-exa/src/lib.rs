//! # product-ora-exa
//!
//! Vendor: Oracle. Product-fndn crate for **Oracle
//! Exadata** — the engineered-system appliance running Oracle
//! Database on dedicated storage cells with Smart Scan offload,
//! Smart Flash Cache, and Hybrid Columnar Compression. Distinct
//! product line from on-prem [`product-oracle`] (any-server
//! installs), from [`product-ora-adb`] (cloud DBaaS), and from
//! [`product-ora-oda`] (entry-level appliance).
//!
//! Identity carries the Exadata-specific topology bits — cell
//! servers, ASM disk groups backed by cell disks — alongside the
//! standard Oracle DSN. The DB still speaks SQL*Net like any
//! other Oracle DB, so reuse the same `dsn` shape; the storage
//! layer is what's different.
//!
//! Backup model is RMAN with `BACKUP FORMAT '<asm_group>/...'`
//! when an ASM disk group is set; smart_scan / flash_cache /
//! IORM objective settings are informational and stamped into
//! audit metadata. Mode dispatch + cellcli health checks are
//! backup-job concerns and stay in the extractor's
//! `OraExaBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// IORM (I/O Resource Manager) objective for an Exadata workload.
/// Tells the storage cells how to prioritize backup I/O against
/// OLTP workloads. Stamped into backup metadata; runtime IORM is
/// configured at the cluster level via `ALTER IORMPLAN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum IormObjective {
    /// Prioritize OLTP latency over backup throughput. Default
    /// for production where backups must not impact users.
    #[default]
    LowLatency,
    /// Balance OLTP and backup. Reasonable for off-hours backups.
    Balanced,
    /// Prioritize backup throughput. Use for maintenance windows
    /// where the database isn't serving live traffic.
    HighThroughput,
}

impl IormObjective {
    pub fn as_label(self) -> &'static str {
        match self {
            IormObjective::LowLatency => "low_latency",
            IormObjective::Balanced => "balanced",
            IormObjective::HighThroughput => "high_throughput",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Oracle DSN — `oracle://user[:pass]@host:port/SID`.
    /// On Exadata, `host:port` typically points at a SCAN
    /// listener fronting the RAC cluster.
    pub dsn: String,

    /// Exadata storage-cell server hostnames (e.g.
    /// `["cell01", "cell02", "cell03"]`).
    #[serde(default)]
    pub cell_servers: Vec<String>,

    /// ASM disk group backed by Exadata cell disks. Required for
    /// production Exadata since RMAN backups must land on cell-
    /// disk-backed storage (typically `+RECO` or `+FRA`). When
    /// set, BACKUP FORMAT clauses use `<asm_group>/...`
    /// instead of a posix path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asm_disk_group: Option<String>,

    /// Whether smart scan offload is enabled (kicks in
    /// transparently at the cell layer when the DB resides on
    /// cell disks). Stamped into backup metadata.
    #[serde(default = "default_true")]
    pub smart_scan_enabled: bool,

    /// Whether smart flash cache is enabled. Stamped into
    /// backup metadata.
    #[serde(default = "default_true")]
    pub flash_cache_enabled: bool,

    /// IORM objective for this workload.
    #[serde(default)]
    pub iorm_objective: IormObjective,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("RMAN failed ({phase}): exit={exit_code}, stderr={stderr}")]
    RmanFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("cellcli failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CellcliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("ASM error: {0}")]
    Asm(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-ora-exa",
    category: "db",
    vendor: "ora-exa",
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
        let expect: bool = true;
        assert_eq!(default_true(), expect);
    }
}
