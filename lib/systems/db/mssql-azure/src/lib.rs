//! # product-mssql-azure
//!
//! Vendor: Microsoft. Product-fndn crate for **Azure SQL
//! Database** — the multi-tenant DBaaS variant of SQL Server
//! (`<server>.database.windows.net`). Distinct product line from
//! on-prem [`product-mssql`] and from [`product-mssql-managed-instance`]
//! (single-tenant managed) and [`product-mssql-rds`] (AWS RDS).
//!
//! Different control plane (Azure ARM via `az sql`), different
//! auth surface (SQL auth + Azure AD universal), different
//! identity (server-name + resource-group + subscription, NOT a
//! plain TCP host). Backup model is bacpac export via `sqlpackage`
//! plus LTR / STR retention queries via `az`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Auth {
    /// SQL auth: `<user>@<server>` + password.
    #[default]
    Sql,
    /// Azure AD universal auth (caller has run `az login`).
    AzureActiveDirectory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Azure SQL server name (the `<server>` in
    /// `<server>.database.windows.net`).
    pub server_name: String,
    /// Azure resource group. Required for ARM operations
    /// (LTR list, STR policy show).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_group: Option<String>,
    /// Azure subscription ID. Optional — falls back to the
    /// active `az` context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Database name.
    pub database: String,

    #[serde(default)]
    pub auth: Auth,
    /// Username (SQL auth). For server-scoped SQL auth, use just
    /// the local part — sqlpackage doesn't require the @<server>
    /// suffix the way pg_dump-against-flexible does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Password (SQL auth only — ignored under AzureActiveDirectory).
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

impl Config {
    /// Fully-qualified server FQDN. Adds the
    /// `.database.windows.net` suffix when missing.
    pub fn fully_qualified_server(&self) -> String {
        if self.server_name.contains('.') {
            self.server_name.clone()
        } else {
            format!("{}.database.windows.net", self.server_name)
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Azure SQL returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("sqlpackage failed ({phase}): exit={exit_code}, stderr={stderr}")]
    SqlPackageFailed {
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
    id: "ontos-db-mssql-azure",
    category: "db",
    vendor: "mssql-azure",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
