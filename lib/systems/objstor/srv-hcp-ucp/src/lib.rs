//! # product-srv-hcp-ucp
//!
//! Vendor: Hitachi Vantara. **HCP on Hitachi UCP** —
//! HCP deployed on Hitachi **Unified Compute Platform**
//! (UCP), the vendor's converged-infrastructure reference
//! architecture. Co-locates HCP nodes with general compute
//! workloads on the same UCP racks, with Hitachi-managed
//! networking + storage fabric. Common in private-cloud +
//! service-provider deployments where the customer wants
//! Hitachi-architected co-location rather than separate HCP
//! racks. Sister to [`product-srv-hcp-appliance`] (standalone
//! HCP nodes), [`product-srv-hcp-vm`] (customer hypervisor),
//! and [`product-srv-hcp-cloud`] (HCP for Cloud Scale).
//!
//! Notable UCP-deployment surface:
//!   - **UCP Advisor** — Hitachi's UCP-orchestration
//!     control plane; provisions HCP capacity alongside
//!     vSphere / Kubernetes / SAP HANA workloads on the
//!     same fabric.
//!   - **Shared fabric** — UCP networking is FC + Ethernet
//!     converged via Brocade / Cisco MDS. HCP IO competes
//!     with neighbour workloads — Hitachi-supplied QoS
//!     profiles enforce the carve-out.
//!   - **VSP backend** — UCP-resident HCP often points its
//!     bulk-tier at a VSP storage system rather than local
//!     drives, so the failure domain extends across
//!     additional vendor surfaces.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches HCP System Management UI).
    pub cluster_name: String,
    /// HCP System Management API endpoint —
    /// `https://<mgmt>:9090/mapi`.
    pub mgmt_endpoint: String,
    /// UCP Advisor endpoint (the converged-platform control
    /// plane).
    pub ucp_advisor_endpoint: String,
    /// Tenant scope. None = system-tenant operations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// Namespace within the tenant. None = tenant-wide ops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Deduplication,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Tiering,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("System Management API HTTP error: {0}")]
    Mapi(String),
    #[error("UCP Advisor HTTP error: {0}")]
    UcpAdvisor(String),
    #[error("HS3 / HS-REST data-plane HTTP {status}: {message}")]
    Hs { status: u16, message: String },
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("tenant `{tenant}` not found in cluster `{cluster_name}`")]
    TenantNotFound { cluster_name: String, tenant: String },
    #[error("namespace `{namespace}` not found in tenant `{tenant}`")]
    NamespaceNotFound { tenant: String, namespace: String },
    #[error("UCP-fabric QoS limit reached for HCP — IO throttled: {0}")]
    UcpQosThrottle(String),
    #[error("VSP backend unreachable from HCP nodes: {0}")]
    VspBackendDown(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-srv-hcp-ucp",
    category: "objstor",
    vendor: "srv-hcp-ucp",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
