//! # product-azure-event-grid
//!
//! Vendor: Microsoft. Event-routing service for reactive architectures — Azure's analog of AWS EventBridge. Topics + system topics (Azure-resource-emitted events) + partner topics. Filtering + multi-target delivery. Push-based (delivers to handlers) rather than pull-based. Identity is the topic resource ID. Auth via SAS or Microsoft Entra ID.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Shared Access Signature (SAS) — legacy / scoped token.
    Sas { sas_token_env: String },
    /// Microsoft Entra ID (formerly Azure AD) service
    /// principal — production standard.
    EntraId {
        client_id: String,
        client_secret_env: String,
        tenant_id: String,
    },
    /// Managed identity (system-assigned or user-assigned).
    ManagedIdentity {
        client_id: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TopicKind {
    Custom,
    System,
    Partner,
    Domain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub topic_resource_id: String,
    pub topic_kind: TopicKind,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Event Grid error: {0}")]
    EventGrid(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("topic `{topic_resource_id}` not found")]
    TopicNotFound { topic_resource_id: String },
    #[error("subscription handler `{handler}` returned non-2xx: {message}")]
    HandlerRejection { handler: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-azure-event-grid",
    category: "msg",
    vendor: "azure-event-grid",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
