//! # product-mysql
//!
//! Vendor: Oracle Corporation. Product-fndn crate for
//! **MySQL** — discovered via the `mysql` / `mysqldump` CLI
//! tools. Auth is named in the DSN by reference (`password_ref=`); CLI
//! credentials can also come from `~/.my.cnf`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use ifas_entity::RunnerKind;

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    /// MySQL DSN — `mysql://user@host:port/dbname`, without a password:
    /// the password is named by `password_ref=` (`vault:<connection>/<path>%23<field>`
    /// in OpenBao, `env:NAME`, `file:/path`) and reaches the client as
    /// `MYSQL_PWD` or an option file, never on its command line
    /// ([`onto_core::DsnConfig`]). An inline `user:pass@` is reported by
    /// `DsnConfig::secret_findings`.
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
// The configuration check of this ontos (onto_core::check_config).
onto_core::register_config!("ontos-db-mysql", Config);

onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-mysql",
    category: "db",
    vendor: "mysql",
    object_kinds: &[ifas_entity::AssetKind::Data(ifas_entity::DataKind::Database)],
    capabilities: &[ifas_entity::KnownCapability::Discoverable, ifas_entity::KnownCapability::Extractable, ifas_entity::KnownCapability::Emittable, ifas_entity::KnownCapability::Protectable, ifas_entity::KnownCapability::Migratable],
    actions: &[ifas_entity::KnownAction::Discover, ifas_entity::KnownAction::Extract, ifas_entity::KnownAction::Emit, ifas_entity::KnownAction::Protect, ifas_entity::KnownAction::Migrate],
    links: &[ifas_entity::RelationshipKind::HostedOn],
}}

// Versions (MySQL 8.0 to 8.4 LTS and the 9.x innovation releases), stability, identity.
onto_core::register_ontos_meta! { onto_core::OntosMeta {
    id: "ontos-db-mysql",
    stability: onto_core::Stability::Stable,
    versions: &[onto_core::VersionRange { from: "8.0", to: Some("8.4") }, onto_core::VersionRange { from: "9.0", to: None }],
    identity: &["host", "port", "server_uuid"],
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
            dsn: "mysql://ao:hunter2@db1/ao".into(),
            schemas: vec![],
            executor: RunnerKind::default(),
        };
        assert!(!format!("{c:?}").contains("hunter2"));
        assert!(!c.dsn_without_password().contains("hunter2"));
        assert_eq!(c.secret_findings().len(), 1);
        let r = Config { dsn: "mysql://ao@db1/ao?password_ref=env:AO_DB_PW".into(), ..c };
        assert!(r.secret_findings().is_empty());
        assert_eq!(r.dsn_without_password(), "mysql://ao@db1/ao");
    }
}
