//! # product-ora-oda
//!
//! Vendor: Oracle. Product-fndn crate for **Oracle
//! Database Appliance (ODA)** — entry-level engineered system
//! with Oracle Database pre-installed and managed via the
//! `odacli` CLI. Distinct product line from on-prem
//! [`product-oracle`] (any-server installs), from
//! [`product-ora-adb`] (cloud DBaaS), and from
//! [`product-ora-exa`] (high-end engineered system).
//!
//! Identity is the database UUID registered with `odacli` —
//! ODA-managed databases are addressed by the appliance's own
//! catalog, not by a host/port. The driver runs `odacli` on the
//! appliance itself; sudo-as-root is often required and lives
//! in `sudo_user`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Database id (UUID) registered with the ODA. Operators
    /// get this from `odacli list-databases`.
    pub database_id: String,

    /// Optional `sudo` user to invoke `odacli` as. Many ODA
    /// installations require `sudo -u root odacli ...`; setting
    /// this to `Some("root")` prepends `sudo -u root` to the
    /// command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sudo_user: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("odacli failed ({phase}): exit={exit_code}, stderr={stderr}")]
    OdacliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("ODA job did not reach terminal state within {elapsed_secs}s (last state: {state})")]
    JobTimeout { elapsed_secs: u64, state: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-ora-oda",
    category: "db",
    vendor: "ora-oda",
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Emittable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Emit, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
