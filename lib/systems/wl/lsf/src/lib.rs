//! # product-lsf
//!
//! Vendor: IBM (acquired Platform Computing 2012; brand
//! evolved Platform LSF → IBM Platform LSF → IBM Spectrum
//! LSF → IBM Storage Scale partner workload manager).
//! Enterprise HPC batch scheduler — long the LSF /
//! Slurm / PBS triumvirate's commercial entry. Common
//! in semiconductor (EDA workflows), pharma (genomics
//! pipelines), aerospace (CFD).
//!
//! Notable LSF vocabulary:
//!   - **Cluster** — the unit of management. LSF
//!     MultiCluster federates multiple LSF clusters.
//!   - **Master host** — the cluster's master LIM (Load
//!     Information Manager) + MBD (Master Batch
//!     Daemon).
//!   - **Queue** — named resource pool with priority,
//!     limits, host preference.
//!   - **Project** + **fairshare** — usage tracking for
//!     bank-account-style scheduling.
//!   - **Service Level Agreements (SLAs)** — guarantee
//!     job completion rates; LSF reserves resources to
//!     meet them.
//!   - **App Center** — IBM's web UI for LSF.
//!   - **`bsub` / `bjobs` / `bqueues` / `bhosts`** — the
//!     `b*` (batch) CLI family.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// LSF native auth — `lsf.conf` LSF_AUTH parameter
    /// drives behaviour (eauth, ident, none).
    LsfNative,
    /// External Auth via `eauth` plugin (Kerberos, LDAP,
    /// etc.).
    Eauth { eauth_plugin: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    /// LSF master host FQDN.
    pub master_host: String,
    /// `LSF_ENVDIR` — directory containing `lsf.conf` +
    /// other LSF env files. `bsub` etc. need it to find
    /// the cluster.
    pub lsf_envdir: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("LSF CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("eauth handshake failed: {0}")]
    Eauth(String),
    #[error("master host `{master_host}` unreachable / mbatchd not responding")]
    MasterUnreachable { master_host: String },
    #[error("queue `{queue}` not found / not accessible")]
    QueueNotFound { queue: String },
    #[error("project `{project}` not authorised for fairshare")]
    ProjectNotAuthorised { project: String },
    #[error("job `{job_id}` not found in mbatchd or accounting")]
    JobNotFound { job_id: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wl-lsf",
    category: "wl",
    vendor: "lsf",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Schedule, asif_entity::KnownAction::ManageWorkload],
    links: &[],
}}
