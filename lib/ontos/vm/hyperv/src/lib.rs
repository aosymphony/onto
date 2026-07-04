//! # product-hyperv
//!
//! Vendor: Microsoft. Product-fndn crate for **Hyper-V** —
//! discovered via PowerShell (`pwsh` / `Get-VM`). `executor` says
//! whether to run the PowerShell locally, via PSRemoting (set
//! `executor` to `Ssh` or `Custom { kind_id: "winrm", … }`), or
//! inside a container.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::RunnerKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Where to run pwsh / PowerShell-Remoting commands.
    #[serde(default)]
    pub executor: RunnerKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("pwsh command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
    #[error("json ({0}): {1}")]
    Json(String, String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-vm-hyperv",
    category: "vm",
    vendor: "hyperv",
    object_kinds: &[fndn_asset::AssetKind::Compute(fndn_asset::ComputeKind::VirtualMachine)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
