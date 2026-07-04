//! # product-commvault
//!
//! Vendor: Commvault Systems. Product-fndn crate for the
//! Commvault platform — REST API at `/SearchSvc/CVWebService.svc/*`.
//! Native auth is bearer token (use `Auth::Bearer`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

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
    id: "ontos-prot-commvault",
    category: "prot",
    vendor: "commvault",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::BackupSystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
