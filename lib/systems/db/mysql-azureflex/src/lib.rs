//! # product-mysql-azureflex
//!
//! Vendor: Microsoft (hosting MySQL). Product-fndn crate
//! for **Azure Database for MySQL Flexible Server** — Microsoft's
//! second-generation managed-MySQL offering (replaces the older
//! Single Server). Distinct product line from on-prem
//! [`product-mysql`] and from sibling cloud-hosted MySQL flavours
//! ([`product-mysql-aurora`], [`product-mysql-cloudsql`],
//! [`product-mysql-rds`]).
//!
//! Identity is the Flexible Server name + Azure resource group
//! + subscription + endpoint FQDN
//! (`<server>.mysql.database.azure.com`). Backup model is
//! `az mysql flexible-server backup create` plus mysqldump
//! against the endpoint — mode dispatch lives in the extractor.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Flexible Server name (e.g. `prod-mysql-1`).
    pub server_name: String,
    /// Azure resource group that owns the server. Required for
    /// ARM operations.
    pub resource_group: String,
    /// Azure subscription id. Required.
    pub subscription: String,
    /// Server endpoint FQDN (typically
    /// `<server>.mysql.database.azure.com`).
    #[serde(default)]
    pub endpoint: String,
    /// MySQL port at the endpoint (default 3306).
    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

fn default_port() -> u16 {
    3306
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Azure MySQL Flexible Server returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("mysqldump failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MysqldumpFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("az CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    AzCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-mysql-azureflex",
    category: "db",
    vendor: "mysql-azureflex",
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
    }
}
