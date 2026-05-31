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

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::NonPosix,
    foundation_asset::FsAttribute::Snapshot,
    foundation_asset::FsAttribute::Replication,
    foundation_asset::FsAttribute::Compression,
    foundation_asset::FsAttribute::Deduplication,
    foundation_asset::FsAttribute::Encryption,
    foundation_asset::FsAttribute::Tiering,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Enterprise,
    foundation_asset::FsAttribute::Lnx,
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
