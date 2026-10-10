//! # product-pg-flexible
//!
//! Vendor: Microsoft (hosting Postgres). Product-fndn crate
//! for **Azure Database for Postgres Flexible Server** —
//! Microsoft's second-generation managed-Postgres offering
//! (replaces the older Single Server). Distinct product line from
//! on-prem [`product-postgres`] and from sibling cloud-hosted
//! Postgres flavours ([`product-pg-aurora`], [`product-pg-cloudsql`],
//! [`product-pg-rds`]).
//!
//! Identity is the Flexible Server name + Azure resource group
//! + subscription + endpoint FQDN
//! (`<server>.postgres.database.azure.com`). Backup model is
//! `az postgres flexible-server backup create` plus pg_dump
//! against the endpoint — mode dispatch lives in the extractor.
//!
//! Note: Flexible Server's connection user must be the
//! `<user>@<server>` form. The extractor appends `@<server>`
//! automatically when needed; the `username` field here carries
//! just the local part.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Flexible Server name (Azure-scoped).
    pub server_name: String,
    /// Azure resource group. Required for ARM operations.
    pub resource_group: String,
    /// Azure subscription id. Optional — falls back to active
    /// `az` context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Server endpoint FQDN (typically
    /// `<server>.postgres.database.azure.com`).
    #[serde(default)]
    pub server_endpoint: String,
    /// Postgres port (default 5432).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Database name (when extraction is database-scoped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database: Option<String>,

    /// Username — local part only; the extractor appends
    /// `@<server>` for the wire connection.
    #[serde(default = "default_admin")]
    pub username: String,
    /// Password (passed via PGPASSWORD env, never on argv).
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

fn default_port() -> u16 {
    5432
}

fn default_admin() -> String {
    "azureuser".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Azure Postgres Flexible Server returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("pg_dump failed ({phase}): exit={exit_code}, stderr={stderr}")]
    PgDumpFailed {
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
    id: "ontos-db-pg-flexible",
    category: "db",
    vendor: "pg-flexible",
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
        let expect: u16 = 5432;
        assert_eq!(default_port(), expect);
        let expect: String = "azureuser".into();
        assert_eq!(default_admin(), expect);
    }
}
