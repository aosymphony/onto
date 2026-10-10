//! # product-htcondor
//!
//! Vendor: University of Wisconsin-Madison (Center for
//! High Throughput Computing). **HTCondor** — high-
//! throughput computing (HTC) workload manager. Distinct
//! from HPC schedulers in optimising for many small
//! independent jobs across heterogeneous resources —
//! including opportunistic use of idle desktop /
//! workstation capacity. Powers the Open Science Grid +
//! many physics / astronomy collaborations.
//!
//! Notable HTCondor vocabulary:
//!   - **Pool** — set of resources advertising to a
//!     central manager.
//!   - **Collector** — central daemon that aggregates
//!     resource ads + job ads.
//!   - **Negotiator** — matches job ads to resource ads
//!     (matchmaking).
//!   - **Schedd** — submit-side daemon; queue + queue
//!     manager.
//!   - **Startd** — execute-side daemon; reports machine
//!     state to the collector.
//!   - **ClassAd** — HTCondor's attribute-value
//!     advertisement language; the lingua franca for
//!     all match decisions.
//!   - **Glidein** — overlay HTCondor on top of another
//!     batch system (e.g. Slurm, PBS) — common at
//!     supercomputer centres that want HTC semantics
//!     atop HPC infrastructure.
//!   - **`condor_submit` / `condor_q` / `condor_status`**
//!     — the `condor_*` CLI family.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Token-based (HTCondor 9.0+).
    Token { token_env: String },
    /// SciTokens / IDTokens (federated auth — common in
    /// Open Science Grid).
    SciTokens { token_env: String },
    /// X.509 certificate (legacy, common in WLCG).
    X509 {
        proxy_file: PathBuf,
    },
    /// File-system / claim-to-be auth (legacy, dev only).
    FsRemote,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Collector host (`condor_collector`). The pool's
    /// well-known address.
    pub collector_host: String,
    /// Optional schedd to submit through. None = local
    /// schedd.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedd: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTCondor CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("collector unreachable at `{collector_host}`")]
    CollectorUnreachable { collector_host: String },
    #[error("schedd `{schedd}` not found in pool")]
    ScheddNotFound { schedd: String },
    #[error("ClassAd parse error: {0}")]
    ClassAdParse(String),
    #[error("matchmaking failed for job `{job_id}`: {reason}")]
    MatchmakingFailed { job_id: String, reason: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wl-htcondor",
    category: "wl",
    vendor: "htcondor",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Schedule, asif_entity::KnownAction::ManageWorkload],
    links: &[],
}}
