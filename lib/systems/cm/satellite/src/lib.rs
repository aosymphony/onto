//! # ontos-cm-satellite
//!
//! Product-fndn crate for **Red Hat Satellite** (6.x) — Foreman with
//! Katello, Pulp and Candlepin as Red Hat ships and supports it. The API is
//! Foreman/Katello's, so the model is `ontos-cm-foreman`'s, re-exported;
//! this crate carries Satellite's own identity in the ontology.

#![forbid(unsafe_code)]

pub use ontos_cm_foreman::{Auth, Config, Error, ObjectType};

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-satellite",
    category: "cm",
    vendor: "satellite",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod tests {
    #[test]
    fn the_foreman_model_is_the_model() {
        assert_eq!(super::ObjectType::ALL.len(), ontos_cm_foreman::ObjectType::ALL.len());
    }
}
