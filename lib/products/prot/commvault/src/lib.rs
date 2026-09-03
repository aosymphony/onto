//! # product-commvault
//!
//! Vendor: Commvault Systems. Product-fndn crate for the
//! Commvault platform — REST API at `/SearchSvc/CVWebService.svc/*`.
//! Native auth is bearer token (use `Auth::Bearer`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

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
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::BackupSystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
