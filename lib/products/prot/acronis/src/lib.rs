//! # product-acronis
//!
//! Vendor: Acronis. Product-fndn crate for Acronis Cyber
//! Protect Cloud — multi-tenant cloud backup. Native auth is
//! OAuth2 client-credentials (use `Auth::OAuth2`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::HttpServiceAuth as Auth;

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
    id: "ontos-prot-acronis",
    category: "prot",
    vendor: "acronis",
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::BackupSystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
