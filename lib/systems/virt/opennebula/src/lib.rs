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

pub use asif_entity::RunnerKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Where to run the `one*` CLIs.
    #[serde(default)]
    pub executor: RunnerKind,
    /// OpenNebula XML-RPC / REST endpoint (e.g.
    /// `http://one-frontend:2633/RPC2`). Only used by REST-
    /// backed executors; the shell CLIs read `ONE_XMLRPC`
    /// from their own environment. Empty = CLI default.
    #[serde(default)]
    pub endpoint: String,
    /// Reference (not a literal!) to the `user:password` or
    /// session-token secret. Resolved out-of-band by the
    /// credential store — this crate never holds the secret
    /// material. Mirrors the `ONE_AUTH` file handle the CLIs
    /// consume. Empty = ambient CLI auth.
    #[serde(default)]
    pub session_ref: String,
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
    id: "ontos-virt-opennebula",
    category: "vm",
    vendor: "opennebula",
    object_kinds: &[asif_entity::AssetKind::Compute(asif_entity::ComputeKind::VirtualMachine)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
