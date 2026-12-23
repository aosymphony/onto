//! # onto-core — the ontology registration substrate
//!
//! `ao-onto` is the AO **ontology**; each `ontos-*` member crate describes
//! one *ontos* — the symbolic description of one external system / asset /
//! configuration-item kind. This crate is where every ontos **registers
//! itself**, so the platform has one link-time view of the whole ontology.
//!
//! The description is **symbolic, not a vector**: an [`OntosType`] states,
//! in types the compiler and a model can both reason over, which canonical
//! [`AssetKind`]s the ontos manifests as, what it supports
//! ([`KnownCapability`]), which executor [`KnownAction`]s apply, and which
//! [`RelationshipKind`]s it participates in. The action ⇄ capability gate
//! lives in `ifas_entity` ([`KnownAction::required_capability`]); an ontos
//! declares its capabilities and the applicable actions follow.
//!
//! ## Registering an ontos
//!
//! ```ignore
//! use ifas_entity::{AssetKind, DataKind, KnownAction, KnownCapability, RelationshipKind};
//! use onto_core::{register_ontos, OntosType};
//!
//! register_ontos! { OntosType {
//!     id: "ontos-db-pg",
//!     category: "db",
//!     vendor: "postgres",
//!     object_kinds: &[AssetKind::Data(DataKind::Database)],
//!     capabilities: &[KnownCapability::Discoverable, KnownCapability::Protectable],
//!     actions: &[KnownAction::Discover, KnownAction::Protect],
//!     links: &[RelationshipKind::HostedOn],
//! }}
//! ```
//!
//! ## Collecting the ontology
//!
//! ```ignore
//! for ontos in onto_core::all() {
//!     println!("{} supports {:?}", ontos.id, ontos.capabilities);
//! }
//! let protectable = onto_core::by_capability(KnownCapability::Protectable).count();
//! ```
//!
//! Collection is **link-time**: `inventory` gathers every registered
//! `OntosType` in the final binary's dependency graph. A facade crate that
//! depends on the ontos crates it wants visible is what pulls them into the
//! graph (see the package-structure registry note).

use ifas_entity::{AssetKind, KnownAction, KnownCapability, RelationshipKind};

// Re-export so the `register_ontos!` macro resolves `$crate::inventory`
// from any downstream crate without it depending on `inventory` directly.
pub use inventory;
pub use serde_json;

pub mod crosswalk;
pub mod meta;
pub mod owl;
pub use crosswalk::{crosswalk, Crosswalk, OtelName};
pub use meta::{identity_keys, meta, stability, version_supported, OntosMeta, Stability, VersionRange};

/// A registered object type — one *ontos*: the symbolic description of one
/// external system / asset / configuration-item kind.
///
/// All fields are `'static` so an ontos can be declared as a `const` value
/// and submitted into the link-time registry.
#[derive(Debug, Clone)]
pub struct OntosType {
    /// Crate id, e.g. `"ontos-db-pg"`.
    pub id: &'static str,
    /// Category segment, e.g. `"db"`.
    pub category: &'static str,
    /// Vendor / product segment, e.g. `"postgres"`.
    pub vendor: &'static str,
    /// Canonical asset kinds this ontos manifests as (the object types).
    pub object_kinds: &'static [AssetKind],
    /// What this ontos supports — the capability gates.
    pub capabilities: &'static [KnownCapability],
    /// Executor actions applicable to this ontos.
    pub actions: &'static [KnownAction],
    /// Relationship kinds this ontos participates in.
    pub links: &'static [RelationshipKind],
}

inventory::collect!(OntosType);

/// Register an [`OntosType`] into the link-time ontology registry.
///
/// Thin wrapper over [`inventory::submit!`] so `ontos-*` crates depend only
/// on `onto-core`.
#[macro_export]
macro_rules! register_ontos {
    ($t:expr) => {
        $crate::inventory::submit! { $t }
    };
}

/// THE CONFIGURATION CHECK of an ontos: its `Config` type registered with
/// the parser that reads it, so a given configuration is checked against
/// the vocabulary without the caller linking the type.
pub struct ConfigCheck {
    /// The ontos id, e.g. `"ontos-db-pg"`.
    pub id: &'static str,
    /// The Rust type name of the configuration (for a message).
    pub type_name: &'static str,
    /// Parse a JSON document as the configuration.
    pub check: fn(&serde_json::Value) -> Result<(), String>,
}

inventory::collect!(ConfigCheck);

/// Register an ontos's `Config` for [`check_config`]:
/// `onto_core::register_config!("ontos-db-pg", Config);`
#[macro_export]
macro_rules! register_config {
    ($id:expr, $ty:ty) => {
        $crate::inventory::submit! { $crate::ConfigCheck {
            id: $id,
            type_name: ::core::stringify!($ty),
            check: |v| $crate::serde_json::from_value::<$ty>(v.clone()).map(|_| ()).map_err(|e| e.to_string()),
        } }
    };
}

/// Why a configuration was not accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// No ontos of that id registered a configuration.
    UnknownOntos { id: String },
    /// The document is not a configuration of that ontos (the parser's words:
    /// a missing field, a wrong type, an unknown variant).
    Invalid { id: String, why: String },
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::UnknownOntos { id } => write!(f, "{id}: no ontos of that id has a configuration"),
            ConfigError::Invalid { id, why } => write!(f, "{id}: not a configuration of this ontos — {why}"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Every registered configuration check.
pub fn config_checks() -> impl Iterator<Item = &'static ConfigCheck> {
    inventory::iter::<ConfigCheck>()
}

/// CHECK A CONFIGURATION: is `config` (JSON) a configuration of the ontos
/// `id`? The ontos's own parser decides — what passes here is what the
/// consumers of the vocabulary read.
pub fn check_config(id: &str, config: &serde_json::Value) -> Result<(), ConfigError> {
    let c = config_checks().find(|c| c.id == id).ok_or_else(|| ConfigError::UnknownOntos { id: id.to_string() })?;
    (c.check)(config).map_err(|why| ConfigError::Invalid { id: id.to_string(), why })
}

/// [`check_config`] of a JSON text.
pub fn check_config_text(id: &str, json: &str) -> Result<(), ConfigError> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| ConfigError::Invalid { id: id.to_string(), why: format!("not JSON: {e}") })?;
    check_config(id, &v)
}

/// Every registered ontos, collected at link time.
pub fn all() -> impl Iterator<Item = &'static OntosType> {
    inventory::iter::<OntosType>()
}

/// Ontos that declare a given capability.
pub fn by_capability(cap: KnownCapability) -> impl Iterator<Item = &'static OntosType> {
    all().filter(move |o| o.capabilities.contains(&cap))
}

/// Ontos to which a given action applies.
pub fn by_action(action: KnownAction) -> impl Iterator<Item = &'static OntosType> {
    all().filter(move |o| o.actions.contains(&action))
}

/// Look up a single ontos by its crate id.
pub fn get(id: &str) -> Option<&'static OntosType> {
    all().find(|o| o.id == id)
}


/// A product configuration that reaches its product through a connection
/// string (`dsn`). The DSN is handed to the client WITHOUT a password
/// ([`DsnConfig::dsn_without_password`]); the password comes from the
/// reference the DSN names with `password_ref=` (`env:`, `file:`,
/// `vault:<connection>/<path>#<field>` for OpenBao) and is passed to the
/// client out of band (PGPASSWORD, MYSQL_PWD, a 0600 option file), never
/// on its command line. A password written inline still works but is
/// reported by [`DsnConfig::secret_findings`].
pub trait DsnConfig {
    /// The connection string as configured.
    fn dsn(&self) -> &str;

    /// The DSN taken apart; an unparsable `password_ref=` is an error.
    fn dsn_parts(&self) -> Result<ifas_entity::DsnParts, ifas_entity::SecretError> {
        ifas_entity::split_dsn(self.dsn())
    }

    /// The DSN without any password or `password_ref=` — what the client
    /// gets on its command line and what a log may show.
    fn dsn_without_password(&self) -> String {
        ifas_entity::secret::dsn_without_password(self.dsn())
    }

    /// The DSN for a log, a report or an error: no password, no
    /// `password_ref=`, every other secret parameter redacted.
    fn dsn_shown(&self) -> String {
        ifas_entity::secret::redact_dsn(&self.dsn_without_password())
    }

    /// The password: the reference resolved when the DSN names one, else
    /// the inline password, else none.
    fn resolve_password(
        &self,
        resolver: &dyn ifas_entity::SecretResolver,
    ) -> Result<Option<ifas_entity::SecretString>, ifas_entity::SecretError> {
        let p = self.dsn_parts()?;
        match (p.password_ref, p.inline_password) {
            (Some(r), _) => resolver.resolve(&r).map(Some),
            (None, inline) => Ok(inline),
        }
    }

    /// What a configuration check reports: an inline password, an
    /// unparsable reference.
    fn secret_findings(&self) -> Vec<String> {
        match self.dsn_parts() {
            Ok(p) => {
                let mut v = Vec::new();
                if p.inline_password.is_some() {
                    v.push("dsn carries the password inline — name it with password_ref=vault:<connection>/<path>%23<field> (OpenBao) or env:/file:".to_string());
                }
                if ifas_entity::secret::dsn_has_password(&p.dsn) {
                    v.push(format!("dsn carries another secret parameter inline: {}", ifas_entity::secret::redact_dsn(&p.dsn)));
                }
                v
            }
            Err(e) => vec![format!("password_ref: {e}")],
        }
    }
}

/// Implement [`DsnConfig`] for a config whose connection string is the
/// field `dsn`.
#[macro_export]
macro_rules! dsn_config {
    ($ty:ty) => {
        impl $crate::DsnConfig for $ty {
            fn dsn(&self) -> &str {
                &self.dsn
            }
        }
    };
}

// A self-registered ontos used to prove the registry wiring end-to-end
// (collected in this crate's own link graph during tests).
#[cfg(test)]
register_ontos! { OntosType {
    id: "ontos-test-fixture",
    category: "test",
    vendor: "fixture",
    object_kinds: &[AssetKind::Data(ifas_entity::DataKind::Database)],
    capabilities: &[KnownCapability::Discoverable, KnownCapability::Protectable],
    actions: &[KnownAction::Discover, KnownAction::Protect],
    links: &[RelationshipKind::HostedOn],
}}

#[cfg(test)]
#[derive(serde::Deserialize)]
#[allow(dead_code)]
struct FixtureConfig {
    endpoint: String,
    #[serde(default)]
    port: u16,
}

#[cfg(test)]
register_config!("ontos-test-fixture", FixtureConfig);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_configuration_is_checked_by_the_ontos_parser() {
        assert!(check_config_text("ontos-test-fixture", r#"{"endpoint":"https://h","port":8443}"#).is_ok());
        assert!(check_config_text("ontos-test-fixture", r#"{"endpoint":"https://h"}"#).is_ok(), "a defaulted field may be left out");
        let e = check_config_text("ontos-test-fixture", r#"{"port":1}"#).unwrap_err();
        assert!(matches!(&e, ConfigError::Invalid { why, .. } if why.contains("endpoint")), "{e}");
        let e = check_config_text("ontos-test-fixture", r#"{"endpoint":"h","port":"x"}"#).unwrap_err();
        assert!(e.to_string().starts_with("ontos-test-fixture: not a configuration of this ontos"), "{e}");
        assert!(matches!(check_config_text("ontos-test-fixture", "{not json"), Err(ConfigError::Invalid { why, .. }) if why.starts_with("not JSON")));
        assert_eq!(check_config_text("ontos-none", "{}"), Err(ConfigError::UnknownOntos { id: "ontos-none".into() }));
        let c = config_checks().find(|c| c.id == "ontos-test-fixture").unwrap();
        assert_eq!(c.type_name, "FixtureConfig");
    }

    #[test]
    fn fixture_is_collected_at_link_time() {
        let f = get("ontos-test-fixture").expect("fixture registered");
        assert_eq!(f.category, "test");
        assert!(f.capabilities.contains(&KnownCapability::Protectable));
    }

    #[test]
    fn capability_and_action_filters_work() {
        assert!(by_capability(KnownCapability::Protectable)
            .any(|o| o.id == "ontos-test-fixture"));
        assert!(by_action(KnownAction::Discover)
            .any(|o| o.id == "ontos-test-fixture"));
    }

    #[test]
    fn declared_actions_respect_their_capability_gate() {
        // Every action an ontos declares must have its gating capability
        // also declared — the ontology stays internally consistent.
        for o in all() {
            for a in o.actions {
                assert!(
                    o.capabilities.contains(&a.required_capability()),
                    "{}: action {:?} needs capability {:?}",
                    o.id, a, a.required_capability()
                );
            }
        }
    }

    #[test]
    fn get_unknown_id_returns_none() {
        assert!(get("ontos-does-not-exist").is_none());
    }

    #[test]
    fn all_yields_at_least_the_fixture() {
        assert!(all().count() >= 1, "the test fixture must be collected");
        assert!(all().any(|o| o.id == "ontos-test-fixture"));
    }

    #[test]
    fn fixture_has_expected_fields() {
        let f = get("ontos-test-fixture").expect("fixture registered");
        assert_eq!(f.id, "ontos-test-fixture");
        assert_eq!(f.category, "test");
        assert_eq!(f.vendor, "fixture");
        assert!(!f.object_kinds.is_empty(), "an ontos must manifest as ≥1 asset kind");
        assert!(f.links.contains(&RelationshipKind::HostedOn));
    }

    #[test]
    fn by_action_and_by_capability_agree_with_the_fixture() {
        assert!(by_action(KnownAction::Protect).any(|o| o.id == "ontos-test-fixture"));
        assert!(by_capability(KnownCapability::Discoverable).any(|o| o.id == "ontos-test-fixture"));
    }

    #[test]
    fn ids_are_unique_across_the_registry() {
        // No two registered ontos may share a crate id (get() would be ambiguous).
        let mut ids: Vec<&str> = all().map(|o| o.id).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "duplicate ontos id in the registry");
    }

    struct Pg {
        dsn: String,
    }
    dsn_config!(Pg);

    #[test]
    fn dsn_config_keeps_the_password_off_the_command_line() {
        struct Fixed;
        impl ifas_entity::SecretResolver for Fixed {
            fn resolve(&self, _: &ifas_entity::SecretRef) -> Result<ifas_entity::SecretString, ifas_entity::SecretError> {
                Ok("from-bao".into())
            }
        }
        let by_ref = Pg { dsn: "postgres://ao@db1/ao?password_ref=vault:bao/ao/pg%23password".into() };
        assert_eq!(by_ref.dsn_without_password(), "postgres://ao@db1/ao");
        assert_eq!(by_ref.resolve_password(&Fixed).unwrap().unwrap().expose(), "from-bao");
        assert!(by_ref.secret_findings().is_empty());
        let inline = Pg { dsn: "postgres://ao:hunter2@db1/ao".into() };
        assert_eq!(inline.dsn_without_password(), "postgres://ao@db1/ao");
        assert_eq!(inline.resolve_password(&Fixed).unwrap().unwrap().expose(), "hunter2");
        assert_eq!(inline.secret_findings().len(), 1);
        let none = Pg { dsn: "postgres://ao@db1/ao".into() };
        assert!(none.resolve_password(&Fixed).unwrap().is_none());
        assert!(none.secret_findings().is_empty());
        // a password holding `@` or `/` is taken whole; a bad reference is a finding, never a leak
        let odd = Pg { dsn: "postgres://ao:hun/t@er2@db1/ao?sslpassword=k3y&password_ref=nonsense".into() };
        assert_eq!(odd.dsn_without_password(), "postgres://ao@db1/ao?sslpassword=k3y");
        assert!(!odd.dsn_shown().contains("k3y") && !odd.dsn_shown().contains("er2"));
        assert!(odd.resolve_password(&Fixed).is_err());
        assert_eq!(odd.secret_findings().len(), 1);
    }
}
