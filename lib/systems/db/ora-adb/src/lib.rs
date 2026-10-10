//! # product-ora-adb
//!
//! Vendor: Oracle. Product-fndn crate for **Oracle
//! Autonomous Database** — the fully-managed cloud DBaaS
//! offering on Oracle Cloud Infrastructure. Distinct product
//! line from on-prem [`product-oracle`] and from the Oracle
//! engineered/appliance products ([`product-ora-exa`],
//! [`product-ora-oda`]).
//!
//! Identity is not a host/port — ADB is reached via a TNS alias
//! resolved from a downloaded wallet, plus the OCI OCID for
//! control-plane operations. mTLS is mandatory; the wallet
//! directory carries `tnsnames.ora` + `cwallet.sso` +
//! `keystore.p12`. The connection user is typically `ADMIN`.
//!
//! Backup model is `expdp` to a `DATA_PUMP_DIR` directory object
//! mapped to OCI Object Storage via `DBMS_CLOUD.CREATE_CREDENTIAL`
//! + `DBMS_CLOUD.GET_OBJECT_STORE_URL`. The schema/table-list +
//! parallelism + compression knobs are backup-job concerns and
//! stay in the extractor's `OraAdbBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// ADB connection string (TNS alias from the wallet, e.g.
    /// `mydb_high`, `mydb_medium`, `mydb_low`).
    pub tns_alias: String,
    /// Path to the ADB wallet directory (contains
    /// `tnsnames.ora`, `cwallet.sso`, `keystore.p12`). Required
    /// for mTLS.
    pub wallet_dir: PathBuf,
    /// OCI Autonomous Database OCID. Required for control-plane
    /// operations (catalog enumeration, backup-job audit).
    pub adb_ocid: String,

    /// Connection username (typically `ADMIN`).
    #[serde(default = "default_admin")]
    pub username: String,
    /// Password (sourced via OCI vault env var rather than
    /// argv — never logged, never serialised).
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

fn default_admin() -> String {
    "ADMIN".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("ADB returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("expdp failed ({phase}): exit={exit_code}, stderr={stderr}")]
    ExpdpFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("oci CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    OciCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-ora-adb",
    category: "db",
    vendor: "ora-adb",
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
        let expect: String = "ADMIN".into();
        assert_eq!(default_admin(), expect);
    }
}
