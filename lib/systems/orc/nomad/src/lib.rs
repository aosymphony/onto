//! # product-nomad
//!
//! Vendor: HashiCorp (IBM-acquired, 2025). **Nomad** —
//! workload orchestrator, deliberately NOT Kubernetes.
//! Single binary, runs Docker / podman / raw exec / Java
//! / qemu workloads. Federation across regions is
//! built-in (many small region-clusters federated into
//! a global fleet, vs Kubernetes's fewer-larger-cluster
//! pattern).
//!
//! Notable Nomad vocabulary:
//!   - **Region** — geo / failure boundary; one Nomad
//!     server cluster per region.
//!   - **Datacenter** — sub-region failure boundary;
//!     workloads can be constrained to specific DCs.
//!   - **Job** — declarative spec (HCL or JSON) of one
//!     or more **task groups**; each group has N
//!     **allocations** scheduled across nodes.
//!   - **Namespace** — multi-tenant scoping (jobs /
//!     ACL policies). Enterprise feature in older
//!     versions, OSS since 1.0.
//!   - **ACL system** — token-based policies; Sentinel
//!     policies for governance (Enterprise).
//!   - **Workload Identity** — Nomad-native identity for
//!     workloads to authenticate to Vault / Consul /
//!     external systems.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No ACL (development / disabled).
    None,
    /// Nomad ACL bootstrap or operator token.
    AclToken { token_env: String },
    /// Mutual TLS for server / client / API.
    Mtls {
        client_cert: PathBuf,
        client_key: PathBuf,
        ca_cert: Option<PathBuf>,
    },
    /// Workload Identity (since Nomad 1.7) — for
    /// workload-side auth flows.
    WorkloadIdentity { identity_audience: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// HTTP API endpoint — `http://nomad:4646` or
    /// `https://nomad:4646` with TLS.
    pub address: String,
    /// Region name — Nomad is multi-region by design;
    /// the address resolves to a server in this region.
    pub region: String,
    /// Optional namespace scope. None = `default`
    /// namespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("nomad CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    NomadCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("HTTP API error: {0}")]
    Api(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("region `{region}` unreachable / no servers responding")]
    RegionUnreachable { region: String },
    #[error("namespace `{namespace}` not found / not authorised")]
    NamespaceNotFound { namespace: String },
    #[error("job `{job_id}` not found")]
    JobNotFound { job_id: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-nomad",
    category: "orc",
    vendor: "nomad",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate, asif_entity::KnownAction::ManageWorkload],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
