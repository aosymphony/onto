//! # product-datto
//!
//! Vendor: Datto / Kaseya. Product-fndn crate for the Datto
//! SIRIS / ALTO platform — REST API auth uses key + secret, mapped
//! onto canonical `Auth::OAuth2` via client_id=key, client_secret=
//! secret (the API uses HMAC over the same pair).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")]
    Transport(String),
    #[error("http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("auth: {0}")]
    Auth(String),
    #[error("schema: {0}")]
    Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-prot-datto",
    category: "prot",
    vendor: "datto",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::BackupSystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
