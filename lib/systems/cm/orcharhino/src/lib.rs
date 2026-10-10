//! # ontos-cm-orcharhino
//!
//! Product-fndn crate for **ATIX orcharhino** — ATIX AG's Foreman/Katello
//! distribution (SLES, Debian/Ubuntu and the RHEL clones side by side).
//! The API is Foreman/Katello's, so the model is `ontos-cm-foreman`'s,
//! re-exported; this crate carries orcharhino's own identity in the
//! ontology.

#![forbid(unsafe_code)]

pub use ontos_cm_foreman::{Auth, Config, Error, ObjectType};

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-orcharhino",
    category: "cm",
    vendor: "orcharhino",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod tests {
    #[test]
    fn the_foreman_model_is_the_model() {
        assert_eq!(super::ObjectType::ALL.len(), ontos_cm_foreman::ObjectType::ALL.len());
    }
}
