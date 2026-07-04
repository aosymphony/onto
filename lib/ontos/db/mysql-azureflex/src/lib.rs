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
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Emittable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Emit, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
