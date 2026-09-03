//! # product-srv-hcp-vm
//!
//! Vendor: Hitachi Vantara. **HCP VM** — the Hitachi Content
//! Platform virtual appliance: same HCP software as the
//! [`product-srv-hcp-appliance`] hardware, but deployed on
//! customer-supplied hypervisors (VMware vSphere, Microsoft
//! Hyper-V, Linux KVM). The Config + protocol surfaces are
//! identical to the hardware appliance; the discriminator
//! is the underlying hypervisor + the operator's own
//! responsibility for capacity / DPL / network topology.
//! Sister to [`product-srv-hcp-ucp`] (converged) +
//! [`product-srv-hcp-cloud`] (HCP for Cloud Scale).
//!
//! Notable VM-deployment surface:
//!   - **Hypervisor** — affects driver / IO-path tuning;
//!     vSphere is the primary supported target, Hyper-V +
//!     KVM follow.
//!   - **DPL responsibility** — on the appliance HCP
//!     guarantees DPL because Hitachi sized the cluster; on
//!     the VM the operator picks the underlying datastore
//!     redundancy (vSAN / RAID-on-FC-SAN / etc.). HCP still
//!     enforces DPL at the cluster layer but the underlying
//!     guarantee is the operator's.
//!   - **Capacity expansion** — adding a node = provisioning
//!     a new VM (no Hitachi-RMA flow).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hypervisor {
    Vsphere,
    HyperV,
    Kvm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches HCP System Management UI).
    pub cluster_name: String,
    /// System Management API endpoint —
    /// `https://<mgmt>:9090/mapi`.
    pub mgmt_endpoint: String,
    /// Tenant scope. None = system-tenant operations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// Namespace within the tenant. None = tenant-wide ops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Hypervisor the cluster nodes run on.
    pub hypervisor: Hypervisor,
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
    #[error("HS3 / HS-REST data-plane HTTP {status}: {message}")]
    Hs { status: u16, message: String },
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("tenant `{tenant}` not found in cluster `{cluster_name}`")]
    TenantNotFound { cluster_name: String, tenant: String },
    #[error("namespace `{namespace}` not found in tenant `{tenant}`")]
    NamespaceNotFound { tenant: String, namespace: String },
    #[error("hypervisor `{hypervisor:?}` API unreachable: {message}")]
    HypervisorApi {
        hypervisor: Hypervisor,
        message: String,
    },
    #[error("retention class `{class}` blocks delete on `{path}`")]
    RetentionBlocksDelete { class: String, path: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-srv-hcp-vm",
    category: "objstor",
    vendor: "srv-hcp-vm",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
