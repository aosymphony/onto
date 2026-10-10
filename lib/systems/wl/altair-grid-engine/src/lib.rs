//! # product-altair-grid-engine
//!
//! Vendor: Altair (acquired Univa 2020). The Grid Engine
//! family lineage: **Sun Grid Engine (SGE)** (1990s) →
//! **Oracle Grid Engine** (post-Sun acquisition) →
//! **Univa Grid Engine** (2011, fork after Oracle dropped
//! it) → **Altair Grid Engine** (2020). Forks include
//! Open Grid Scheduler / OGS (community, less active)
//! and Son of Grid Engine / SoGE (community).
//!
//! Notable Grid Engine vocabulary:
//!   - **Cell** — the cluster's namespace; identified by
//!     `SGE_CELL` env. Default `default`.
//!   - **Master host** — runs `sge_qmaster`.
//!   - **Execution host** — runs `sge_execd`.
//!   - **Queue** — named submission target with policy.
//!   - **Parallel Environment (PE)** — defines how MPI /
//!     parallel jobs are launched.
//!   - **`qsub` / `qstat` / `qdel` / `qhost`** — the
//!     SGE-flavoured `q*` family (slightly different
//!     options than PBS).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// CSP (Certificate Security Protocol) — GE's TLS-like
    /// auth.
    Csp,
    /// AFS / Kerberos forwarding.
    AfsKerberos,
    /// Host-based — legacy.
    HostBased,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// SGE cell name (default `default`).
    pub cell: String,
    /// `SGE_ROOT` — install root directory.
    pub sge_root: PathBuf,
    /// Master host FQDN.
    pub master_host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Grid Engine CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("qmaster unreachable on `{master_host}` cell `{cell}`")]
    QmasterUnreachable { master_host: String, cell: String },
    #[error("queue `{queue}` not found in cell `{cell}`")]
    QueueNotFound { cell: String, queue: String },
    #[error("parallel environment `{pe}` not configured")]
    ParallelEnvNotFound { pe: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wl-altair-grid-engine",
    category: "wl",
    vendor: "altair-grid-engine",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Schedule, asif_entity::KnownAction::ManageWorkload],
    links: &[],
}}
