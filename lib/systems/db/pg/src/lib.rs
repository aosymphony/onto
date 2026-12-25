//! # product-postgres
//!
//! Vendor: PostgreSQL Global Development Group (community).
//! Product-fndn crate for **PostgreSQL** — discovered via
//! the `psql` / `pg_dump` CLI tools (not REST). Auth lives in
//! the DSN as a reference (`password_ref=`), never the password
//! itself; `executor: RunnerKind`
//! says where to run the CLI.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use ifas_entity::RunnerKind;

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    /// PG DSN — `postgres://user@host:port/dbname[?...]`, without a
    /// password: the password is named by the AO parameter
    /// `password_ref=` (`vault:<connection>/<path>%23<field>` in OpenBao,
    /// `env:NAME`, `file:/path`) and reaches psql as `PGPASSWORD`, never
    /// on its command line ([`onto_core::DsnConfig`]). An inline
    /// `user:pass@` still works and is reported by
    /// `DsnConfig::secret_findings`.
    pub dsn: String,
    /// Schemas to discover. Empty = all non-system (excludes
    /// `pg_catalog`, `information_schema`, `pg_toast`).
    #[serde(default)]
    pub schemas: Vec<String>,
    /// Where to run psql / pg_dump.
    #[serde(default)]
    pub executor: RunnerKind,
}

/// Kind of PostgreSQL code-bearing object.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    /// `CREATE FUNCTION ... LANGUAGE plpgsql` etc.
    Function,
    /// `CREATE PROCEDURE` (PG 11+).
    Procedure,
    Trigger,
    View,
}

impl ObjectKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ObjectKind::Function => "function",
            ObjectKind::Procedure => "procedure",
            ObjectKind::Trigger => "trigger",
            ObjectKind::View => "view",
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("psql command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
}


// ── ontology registration ──
// The configuration check of this ontos (onto_core::check_config).
onto_core::register_config!("ontos-db-pg", Config);

onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-pg",
    category: "db",
    vendor: "pg",
    object_kinds: &[ifas_entity::AssetKind::Data(ifas_entity::DataKind::Database)],
    capabilities: &[
        ifas_entity::KnownCapability::Discoverable,
        ifas_entity::KnownCapability::Extractable,
        ifas_entity::KnownCapability::Emittable,
        ifas_entity::KnownCapability::Protectable,
        ifas_entity::KnownCapability::Migratable,
    ],
    actions: &[
        ifas_entity::KnownAction::Discover,
        ifas_entity::KnownAction::Extract,
        ifas_entity::KnownAction::Emit,
        ifas_entity::KnownAction::Protect,
        ifas_entity::KnownAction::Migrate,
    ],
    links: &[ifas_entity::RelationshipKind::HostedOn],
}}

// Versions (PostgreSQL 13 to 18 (the community-supported majors)), stability, identity.
onto_core::register_ontos_meta! { onto_core::OntosMeta {
    id: "ontos-db-pg",
    stability: onto_core::Stability::Stable,
    versions: &[onto_core::VersionRange { from: "13", to: Some("18") }],
    identity: &["host", "port", "system_identifier"],
}}

// Debug without secrets: passwords, tokens and DSN passwords print redacted.
ifas_entity::redacted_debug!(Config { dsn: dsn, schemas: plain, executor: plain });
onto_core::dsn_config!(Config);

/// What a caller of this configuration needs to hand the client its
/// password beside the command line: the DSN contract and the fleet's resolver.
pub use ifas_entity::{FleetResolver, SecretResolver, SecretString};
pub use onto_core::DsnConfig;

#[cfg(test)]
mod secret_tests {
    use super::*;
    use onto_core::DsnConfig;

    #[test]
    fn debug_and_dsn_keep_the_password_out() {
        let c = Config {
            dsn: "postgres://ao:hunter2@db1/ao".into(),
            schemas: vec![],
            executor: RunnerKind::default(),
        };
        assert!(!format!("{c:?}").contains("hunter2"));
        assert!(!c.dsn_without_password().contains("hunter2"));
        assert_eq!(c.secret_findings().len(), 1);
        let r = Config { dsn: "postgres://ao@db1/ao?password_ref=env:AO_DB_PW".into(), ..c };
        assert!(r.secret_findings().is_empty());
        assert_eq!(r.dsn_without_password(), "postgres://ao@db1/ao");
    }
}
