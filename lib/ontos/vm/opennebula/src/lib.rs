//! # product-opennebula
//!
//! Vendor: OpenNebula Systems. Product-fndn crate for
//! **OpenNebula** — discovered via the `onevm` / `onehost` CLI
//! tools (shell). The native XML-RPC endpoint (`oned` on :2633,
//! session auth via `user:password` one_auth strings) is also
//! available; XML-RPC-via-HttpServiceAuth integration is a future
//! Config field.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::RunnerKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Where to run onevm/onehost.
    #[serde(default)]
    pub executor: RunnerKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("onevm command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
    #[error("json: {0}")]
    Json(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-vm-opennebula",
    category: "vm",
    vendor: "opennebula",
    object_kinds: &[fndn_asset::AssetKind::Compute(fndn_asset::ComputeKind::VirtualMachine)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
