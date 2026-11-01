//! # product-mssql-managed-instance
//!
//! Vendor: Microsoft. Product-fndn crate for **Azure SQL
//! Managed Instance** — single-tenant fully-managed SQL Server.
//! Distinct product line from on-prem [`product-mssql`] (different
//! deployment model, ARM control plane), from
//! [`product-mssql-azure`] (multi-tenant DBaaS), and from
//! [`product-mssql-rds`] (AWS RDS for SQL Server).
//!
//! Identity is the MI name + Azure resource group + subscription;
//! the underlying SQL Server still speaks T-SQL on a private
//! endpoint, so connection-time vocabulary (host/port/user/pass)
//! is included alongside the Azure-scoped identifier. Backup
//! model is `BACKUP DATABASE ... TO URL` to a Storage account
//! container (`storage_account` + `container_name` are
//! backup-job knobs, not identity — they live in the extractor).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Auth {
    /// SQL auth: `<user>` + password.
    #[default]
    Sql,
    /// Azure AD universal auth (caller has run `az login`).
    AzureActiveDirectory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Managed Instance name (Azure-scoped).
    pub managed_instance_name: String,
    /// Azure resource group. Required for ARM operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_group: Option<String>,
    /// Azure subscription ID. Optional — falls back to active
    /// `az` context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,

    /// Private endpoint host (the FQDN MI exposes within the
    /// VNet).
    pub host: String,
    /// SQL Server port (default 1433).
    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default)]
    pub auth: Auth,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

fn default_port() -> u16 {
    1433
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Managed Instance returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("sqlcmd failed ({phase}): exit={exit_code}, stderr={stderr}")]
    SqlcmdFailed {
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
    id: "ontos-db-mssql-managed-instance",
    category: "db",
    vendor: "mssql-managed-instance",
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
        let expect: u16 = 1433;
        assert_eq!(default_port(), expect);
    }
}
