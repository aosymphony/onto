//! # product-pbs-pro
//!
//! Vendor: Altair Engineering. **PBS Professional** —
//! Altair's commercial Portable Batch System variant.
//! Long lineage: NASA Ames OpenPBS (1990s) → Altair
//! commercial fork (2003) → present-day PBS Pro.
//! Sister to [`product-openpbs`] (the open-source
//! upstream that Altair re-released under AGPL in 2016).
//!
//! Notable PBS Pro vocabulary:
//!   - **Server** — the central daemon (`pbs_server`).
//!   - **Mom** — the per-node Machine-Oriented Mini-server
//!     daemon that runs jobs.
//!   - **Scheduler** — `pbs_sched`; allocates jobs to
//!     nodes per the configured policy.
//!   - **Queue** — named submission target.
//!   - **Job array** — single submission expanding to N
//!     subjobs.
//!   - **Reservation** — pre-claim of resource window.
//!   - **`qsub` / `qstat` / `qdel`** — the `q*` CLI
//!     family.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Munge — same shared-secret model as Slurm. PBS
    /// Pro added Munge support for cluster-wide auth.
    Munge,
    /// Host-based — trust based on listed submitter hosts.
    /// Legacy default for shared-fs deployments.
    HostBased,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// pbs_server FQDN.
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("PBS CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("pbs_server unreachable at `{server}`")]
    ServerUnreachable { server: String },
    #[error("queue `{queue}` not found")]
    QueueNotFound { queue: String },
    #[error("job `{job_id}` not found")]
    JobNotFound { job_id: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wl-pbs-pro",
    category: "wl",
    vendor: "pbs-pro",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::WorkloadManageable],
    actions: &[iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::ManageWorkload],
    links: &[],
}}
