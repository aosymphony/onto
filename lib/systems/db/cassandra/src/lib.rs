//! # product-cassandra
//!
//! Vendor: Apache Software Fndn. Product-fndn crate
//! for **Apache Cassandra** — distributed wide-column NoSQL DB.
//! Backup is per-node via `nodetool snapshot`; the JMX port (not
//! the CQL port) is the relevant addressing for the snapshot
//! control plane.
//!
//! Snapshot semantics: `nodetool snapshot` flushes memtables and
//! creates hard links into a per-snapshot directory under each
//! keyspace's data dir. The data dir is recorded in audit
//! metadata so restore tooling can locate the snapshot files;
//! this driver doesn't read it directly.
//!
//! Tag generation, keyspace selection, and operator-supplied
//! tag overrides are backup-job concerns and stay in the
//! extractor's `CassandraBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cassandra host where `nodetool` connects. `localhost`
    /// works for the common ssh-launched-local-nodetool pattern.
    #[serde(default = "default_host")]
    pub host: String,
    /// JMX port used by nodetool (default 7199).
    #[serde(default = "default_jmx_port")]
    pub jmx_port: u16,
    /// Username for nodetool JMX auth. Optional — many
    /// deployments leave JMX unauthenticated for localhost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Password file path (read via `nodetool -pwf`). Avoids
    /// leaking credentials on argv.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_file: Option<PathBuf>,
    /// Cassandra data directory (recorded in audit metadata).
    /// Default `/var/lib/cassandra/data`.
    #[serde(default = "default_data_dir")]
    pub data_dir: String,
}

fn default_host() -> String {
    "localhost".into()
}

fn default_jmx_port() -> u16 {
    7199
}

fn default_data_dir() -> String {
    "/var/lib/cassandra/data".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("nodetool failed ({phase}): exit={exit_code}, stderr={stderr}")]
    NodetoolFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("snapshot directory missing or unreadable: {0}")]
    SnapshotDir(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-cassandra",
    category: "db",
    vendor: "cassandra",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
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
        let expect: u16 = 7199;
        assert_eq!(default_jmx_port(), expect);
        let expect: String = "/var/lib/cassandra/data".into();
        assert_eq!(default_data_dir(), expect);
    }
}
