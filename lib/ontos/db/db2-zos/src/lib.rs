//! # product-db2-zos
//!
//! Vendor: IBM. Product-fndn crate for **Db2 for z/OS** —
//! distinct fabric from [`product-db2`] (LUW). Same name and SQL
//! dialect, very different backup surface:
//!
//! | Aspect      | LUW (`product-db2`)             | z/OS (`product-db2-zos`)        |
//! |-------------|---------------------------------|---------------------------------|
//! | Command     | `BACKUP DATABASE`               | `BACKUP SYSTEM`                 |
//! | Invocation  | `db2 -t -v "BACKUP DATABASE …"` | DSN command processor / DSNUPROC JCL |
//! | Scope       | one database at a time          | the entire subsystem (all DBs)  |
//! | Output      | files in `BACKUP DIR`           | DFSMShsm-managed copy pool      |
//! | Recovery    | `RESTORE DATABASE`              | `RECOVER SYSTEM`                |
//!
//! Different vendor tools → different fabric per the established
//! rule.
//!
//! Identity is just the subsystem id (SSID, e.g. `DSN1`); the
//! backup operates on the whole subsystem and the addressing is
//! resolved by the DSN command processor against DSNZPARM.
//! Mode (Full / DataOnly), copypool override, FlashCopy
//! incremental flag, and `dsn` path are backup-job concerns and
//! stay in the extractor's `Db2ZosBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Db2 subsystem id (SSID), e.g. `DSN1`. Addresses one
    /// specific Db2 z/OS subsystem.
    pub subsystem_id: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("dsn failed ({phase}): exit={exit_code}, stderr={stderr}")]
    DsnFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("DFSMShsm copy pool error: {0}")]
    CopyPool(String),
    #[error("FlashCopy increment establishment failed: {0}")]
    FlashCopyIncrement(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-db2-zos",
    category: "db",
    vendor: "db2-zos",
    object_kinds: &[fnas_asset::AssetKind::Data(fnas_asset::DataKind::Database)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Emittable, fnas_asset::KnownCapability::Protectable, fnas_asset::KnownCapability::Migratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Emit, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Migrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
