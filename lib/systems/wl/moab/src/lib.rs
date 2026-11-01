//! # product-moab
//!
//! Vendor: Adaptive Computing. **Moab Workload Manager**
//! — commercial scheduler / policy engine that overlays
//! atop a lower-level resource manager (Slurm / TORQUE /
//! PBS Pro). Adds advanced scheduling features:
//! reservation chains, fairshare hierarchies, SLA
//! enforcement, accounting integration, job templates.
//!
//! Notable Moab vocabulary:
//!   - **Resource Manager Backend** — the underlying
//!     scheduler Moab steers (Slurm / TORQUE / PBS Pro).
//!     Operations dispatch through Moab to the backend.
//!   - **`mschedctl` / `showq` / `mjobctl`** — Moab CLI.
//!   - **Standing reservations** — recurring resource
//!     reservations (e.g. weekly maintenance windows).
//!   - **Account Manager** — fairshare bank-account
//!     hierarchy.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceManagerBackend {
    Slurm,
    Torque,
    PbsPro,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Moab Native — shared-secret auth via `MOABKEY`.
    Native { key_env: String },
    /// Munge (when configured against Slurm backend).
    Munge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Moab server FQDN.
    pub server: String,
    pub backend: ResourceManagerBackend,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Moab CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("Moab server unreachable at `{server}`")]
    ServerUnreachable { server: String },
    #[error("backend `{backend:?}` reported error: {message}")]
    Backend {
        backend: ResourceManagerBackend,
        message: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wl-moab",
    category: "wl",
    vendor: "moab",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::WorkloadManageable],
    actions: &[iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::ManageWorkload],
    links: &[],
}}
