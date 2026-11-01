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

pub use iasf_entity::RunnerKind;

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
    object_kinds: &[iasf_entity::AssetKind::Compute(iasf_entity::ComputeKind::VirtualMachine)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
