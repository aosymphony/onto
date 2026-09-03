//! # product-mysql
//!
//! Vendor: Oracle Corporation. Product-fndn crate for
//! **MySQL** — discovered via the `mysql` / `mysqldump` CLI
//! tools. Auth lives in the DSN per MySQL convention; CLI
//! credentials can also come from `~/.my.cnf`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::RunnerKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// MySQL DSN — `mysql://user[:pass]@host:port/dbname`.
    pub dsn: String,
    /// Schemas to discover. Empty = all non-system (excludes
    /// `mysql`, `information_schema`, `performance_schema`,
    /// `sys`).
    #[serde(default)]
    pub schemas: Vec<String>,
    /// Where to run mysql / mysqldump.
    #[serde(default)]
    pub executor: RunnerKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    Procedure,
    Function,
    Trigger,
    View,
}

impl ObjectKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ObjectKind::Procedure => "procedure",
            ObjectKind::Function => "function",
            ObjectKind::Trigger => "trigger",
            ObjectKind::View => "view",
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("mysql command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-mysql",
    category: "db",
    vendor: "mysql",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
