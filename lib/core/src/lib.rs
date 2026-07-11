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
//! lives in `fndn_asset` ([`KnownAction::required_capability`]); an ontos
//! declares its capabilities and the applicable actions follow.
//!
//! ## Registering an ontos
//!
//! ```ignore
//! use fndn_asset::{AssetKind, DataKind, KnownAction, KnownCapability, RelationshipKind};
//! use onto_core::{register_ontos, OntosType};
//!
//! register_ontos! { OntosType {
//!     id: "ontos-db-postgres",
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

use fndn_asset::{AssetKind, KnownAction, KnownCapability, RelationshipKind};

// Re-export so the `register_ontos!` macro resolves `$crate::inventory`
// from any downstream crate without it depending on `inventory` directly.
pub use inventory;

/// A registered object type — one *ontos*: the symbolic description of one
/// external system / asset / configuration-item kind.
///
/// All fields are `'static` so an ontos can be declared as a `const` value
/// and submitted into the link-time registry.
#[derive(Debug, Clone)]
pub struct OntosType {
    /// Crate id, e.g. `"ontos-db-postgres"`.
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

// A self-registered ontos used to prove the registry wiring end-to-end
// (collected in this crate's own link graph during tests).
#[cfg(test)]
register_ontos! { OntosType {
    id: "ontos-test-fixture",
    category: "test",
    vendor: "fixture",
    object_kinds: &[AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[KnownCapability::Discoverable, KnownCapability::Protectable],
    actions: &[KnownAction::Discover, KnownAction::Protect],
    links: &[RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod tests {
    use super::*;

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
}
