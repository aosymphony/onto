//! # product-slurm
//!
//! Vendor: SchedMD (commercial steward; the project is
//! open-source). **Slurm Workload Manager** — the dominant
//! HPC batch scheduler today. Originally Lawrence Livermore
//! NL (2002); SchedMD spun out for commercial support.
//! Runs the majority of the world's TOP500 supercomputers.
//!
//! Notable Slurm vocabulary:
//!   - **Cluster** — the unit of management. A federation
//!     ties multiple clusters together.
//!   - **slurmctld** — the controller (one active +
//!     optional backup).
//!   - **slurmdbd** — the accounting database daemon
//!     (typically backed by MySQL / MariaDB).
//!   - **Partition** — named queue with policy (priority,
//!     time limits, allowed accounts, node features).
//!   - **Account** + **association** — bank-account-like
//!     hierarchy that gates job submission + tracks usage.
//!   - **QoS** — quality-of-service tier (separate from
//!     partition — same partition can have multiple QoS
//!     priorities).
//!   - **TRES** (Trackable Resources) — countable
//!     resources beyond just CPU + memory (GPU, license,
//!     burst-buffer, energy).
//!   - **Job arrays** — a single submission for many
//!     similar jobs (e.g. parameter sweep).
//!   - **Reservations** — pre-claim of node-time for
//!     scheduled events.
//!
//! Identity is the (cluster_name, controller_endpoint)
//! pair. Operations: `sbatch`, `squeue`, `sinfo`,
//! `scancel`, `scontrol`, `sacct` (CLI) or the REST API
//! (`slurmrestd`, since Slurm 20.02).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// **Munge** — Slurm's traditional shared-secret
    /// authentication daemon. The munge key file is
    /// shared across all nodes; munged signs / verifies
    /// per-RPC credentials.
    Munge { munge_key_file: PathBuf },
    /// **JWT** — newer auth path for slurmrestd (REST API).
    /// JWT issued by `scontrol token` or pre-shared key.
    Jwt { token_env: String },
    /// **Auth/none** — no auth. Dev / single-tenant only.
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    /// slurmctld endpoint — `host:port` (default port 6817).
    pub controller_endpoint: String,
    /// slurmrestd REST endpoint — when using the REST API
    /// rather than CLI/RPC. `https://host:6820/slurm/v0.0.39/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restd_endpoint: Option<String>,
    /// Default partition for job submission. None =
    /// cluster default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partition: Option<String>,
    /// Default account for job submission. None =
    /// user's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Slurm CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("slurmrestd HTTP error: {0}")]
    Restd(String),
    #[error("munge auth error: {0}")]
    MungeAuth(String),
    #[error("partition `{partition}` not found / not accessible")]
    PartitionNotFound { partition: String },
    #[error("account `{account}` not authorised on partition `{partition}`")]
    AccountNotAuthorised { account: String, partition: String },
    #[error("QoS `{qos}` not granted to account `{account}`")]
    QosNotGranted { account: String, qos: String },
    #[error("job `{job_id}` not found in queue or accounting")]
    JobNotFound { job_id: String },
    #[error("slurmctld unreachable at `{controller_endpoint}`")]
    ControllerUnreachable { controller_endpoint: String },
    #[error("slurmdbd unreachable — accounting queries unavailable")]
    DbdUnreachable,
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration ──
// MODELING GAP: no AssetKind fits a workload manager (ApplicationKind has no
// Scheduler/WorkloadManager arm) -> object_kinds left empty; the capability +
// action description is the meaningful part. Fix: add to asif_entity.
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wl-slurm",
    category: "wl",
    vendor: "slurm",
    object_kinds: &[],
    capabilities: &[
        asif_entity::KnownCapability::Schedulable,
        asif_entity::KnownCapability::WorkloadManageable,
    ],
    actions: &[
        asif_entity::KnownAction::Schedule,
        asif_entity::KnownAction::ManageWorkload,
    ],
    links: &[],
}}
