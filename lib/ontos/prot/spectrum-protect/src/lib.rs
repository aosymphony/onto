//! # product-spectrum-protect
//!
//! Vendor: IBM. Product-fndn crate for IBM Spectrum Protect
//! (formerly Tivoli Storage Manager / TSM). `base_url` is the
//! Operations Center (OC) URL. Native auth is Basic; the
//! `dsmadmc_path` field optionally configures a local
//! command-line `dsmadmc` binary path for shell-mediated queries.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// Optional local `dsmadmc` binary path (for shell fallback).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dsmadmc_path: Option<String>,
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
    id: "ontos-prot-spectrum-protect",
    category: "prot",
    vendor: "spectrum-protect",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::BackupSystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
