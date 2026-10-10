//! # product-openpbs
//!
//! Vendor: open-source community (originally Altair-
//! released under AGPLv3 in 2016). **OpenPBS** — the
//! community continuation of the original PBS lineage,
//! sister to commercial [`product-pbs-pro`]. Same
//! `qsub` / `qstat` surface, slightly different feature
//! set + lifecycle.
//!
//! Same architectural primitives as PBS Pro (server +
//! mom + scheduler + queues + job arrays + reservations).
//! Where they differ: enterprise features (cgroups
//! enhancements, certain plugin types, formal support)
//! sit only in PBS Pro.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    Munge,
    HostBased,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("OpenPBS CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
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
    id: "ontos-wl-openpbs",
    category: "wl",
    vendor: "openpbs",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Schedule, asif_entity::KnownAction::ManageWorkload],
    links: &[],
}}
