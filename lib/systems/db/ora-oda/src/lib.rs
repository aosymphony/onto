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
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
