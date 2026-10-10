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

pub use asif_entity::RunnerKind;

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
    id: "ontos-virt-hyperv",
    category: "vm",
    vendor: "hyperv",
    object_kinds: &[asif_entity::AssetKind::Compute(asif_entity::ComputeKind::VirtualMachine)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
