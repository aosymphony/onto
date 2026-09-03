//! # product-srv-weka-appliance-fs
//!
//! Vendor: WEKA. The **WEKApod hardware appliance** native
//! WekaFS protocol server — the cluster-side daemons inside
//! the appliance that serve the proprietary DPDK / RDMA /
//! userspace WekaFS protocol to clients running the
//! [`product-lnx-clt-wekafs`] driver. Distinct from
//! [`product-lnx-srv-wekafs`] (WekaFS *software* on
//! commodity Linux) by form factor: this crate scopes
//! specifically to the WEKApod turnkey hardware deployment
//! where node identity, firmware, drive layout, and Hitachi-
//! style support contract are all part of the product
//! identity. Sister to [`product-srv-weka-appliance-smb`] +
//! [`product-srv-weka-appliance-nfs`] +
//! [`product-weka-appliance`] (hardware-classification
//! facet in stor/).
//!
//! Notable WEKApod-native-fs surface:
//!   - **Backend hosts** — appliance-fixed; capacity scales
//!     by adding WEKApod nodes (vendor-RMA flow), not by
//!     spinning up arbitrary Linux hosts.
//!   - **Front-end + back-end split** — appliance partitions
//!     CPU between protocol gateways + storage backends per
//!     WEKA's standard sizing.
//!   - **Service contract** — vendor-managed firmware +
//!     driver levels; backup tooling that makes assumptions
//!     about behavior should pin to the appliance's
//!     supported WEKA release matrix.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `weka cluster info`).
    pub cluster_name: String,
    /// WMS endpoint — REST base
    /// `https://<mgmt_endpoint>:14000`.
    pub mgmt_endpoint: String,
    /// WEKApod model line (e.g. `WEKApod Nitro`,
    /// `WEKApod Prime`). Useful for capacity-planning lookups
    /// that depend on per-model node spec.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appliance_model: Option<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Tiering,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("WMS HTTP error: {0}")]
    Http(String),
    #[error("WMS auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("backend node `{node}` offline — capacity reduced / degraded")]
    BackendNodeOffline { node: String },
    #[error("WEKApod firmware mismatch on node `{node}`: cluster requires `{required}`, found `{actual}`")]
    FirmwareMismatch {
        node: String,
        required: String,
        actual: String,
    },
    #[error("appliance-warranty / support-contract lookup failed: {0}")]
    SupportContract(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-srv-weka-appliance-fs",
    category: "fs",
    vendor: "srv-weka-appliance-fs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
