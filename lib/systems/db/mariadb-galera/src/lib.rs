//! # product-mariadb-galera
//!
//! Vendor: MariaDB Fndn (engine) + Codership (Galera
//! replication library). Product-fndn crate for **MariaDB
//! Galera Cluster** — synchronous multi-master replication
//! topology. Distinct fabric from on-prem [`product-mariadb`]:
//! same wire protocol, but the cluster-aware backup tooling
//! (`mariabackup --galera-info`) is what makes a restore
//! re-joinable to the cluster.
//!
//! Identity is the donor node (the cluster member chosen to host
//! the backup) plus the cluster address (gcomm:// or comma-
//! separated member list — audit-only, not consulted by the
//! backup commands themselves). Production clusters typically
//! pin a dedicated donor.
//!
//! `release_track` is an audit field: MariaDB ships LTS,
//! Innovation, and Enterprise tracks; the backup tool surface is
//! identical across them, but the field is stamped into audit
//! metadata.
//!
//! Backup-job knobs (mode: PhysicalMariabackup vs
//! LogicalMariadbDump, desync_before_backup, mariabackup tooling
//! paths, parallelism, compression) stay in the extractor's
//! `MariadbGaleraBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Which MariaDB release track the Galera cluster is on.
/// Audit-only metadata — the cluster-aware backup tool surface
/// (`mariabackup --galera-info`) is identical across tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseTrack {
    /// Community LTS — 5-year support windows. Currently 11.4
    /// (May 2024 → May 2029). Recommended for production
    /// Galera clusters.
    #[default]
    Lts,
    /// Community short-term / rolling release between LTS
    /// versions.
    Innovation,
    /// MariaDB Enterprise Server — commercial track. Same
    /// engine + tooling.
    Enterprise,
}

impl ReleaseTrack {
    pub fn as_label(self) -> &'static str {
        match self {
            Self::Lts => "lts",
            Self::Innovation => "innovation",
            Self::Enterprise => "enterprise",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Donor node hostname — the cluster member chosen to host
    /// the backup. Production clusters typically pin a dedicated
    /// donor.
    pub donor_node: String,
    /// gcomm:// or comma-separated member list. Audit-only —
    /// not consulted by the backup commands themselves.
    #[serde(default)]
    pub cluster_address: String,
    /// TCP port on the donor (default 3306).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Username with `BACKUP_ADMIN` / `RELOAD` / `PROCESS`
    /// privileges (default `root`).
    #[serde(default = "default_user")]
    pub username: String,
    /// Password (passed via `MYSQL_PWD` env, never argv).
    #[serde(default, skip_serializing)]
    pub password: Option<String>,

    /// Release track audit field.
    #[serde(default)]
    pub release_track: ReleaseTrack,
}

fn default_port() -> u16 {
    3306
}

fn default_user() -> String {
    "root".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("mariabackup failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MariabackupFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("mariadb-dump failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MariadbDumpFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("WSREP / Galera state error: {0}")]
    WsrepState(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-mariadb-galera",
    category: "db",
    vendor: "mariadb-galera",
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
        let expect: u16 = 3306;
        assert_eq!(default_port(), expect);
        let expect: String = "root".into();
        assert_eq!(default_user(), expect);
    }
}
