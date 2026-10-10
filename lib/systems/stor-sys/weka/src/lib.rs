//! # product-weka-appliance
//!
//! Vendor: WEKA. The **hardware appliance** facet of the
//! WEKA Data Platform — WEKApod (WEKA's branded turnkey
//! pod) plus partner-built nodes (Supermicro / HPE / Dell
//! reference architectures certified by WEKA). Sister
//! product to [`product-lnx-srv-wekafs`] (WekaFS software).
//!
//! Notable hardware vocabulary:
//!   - **WEKApod** — WEKA's pre-integrated reference
//!     hardware (released 2024). Pre-configured backend
//!     hosts + InfiniBand / RoCE network fabric.
//!   - **Backend / Frontend nodes** — backends contribute
//!     NVMe; frontends are the protocol-handler nodes
//!     (NFS / SMB / S3 gateways).
//!   - **NVMe drive count** — per-node, drives the cluster
//!     capacity + IOPS profile.
//!   - **Network fabric** — IB HDR / NDR or 100 / 200 / 400
//!     Gbit Ethernet with RoCE.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    pub mgmt_endpoint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("WMS HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("backend node `{node}` offline / unhealthy")]
    BackendNodeUnhealthy { node: String },
    #[error("network fabric degraded: {reason}")]
    FabricDegraded { reason: String },
    #[error("NVMe drive in node `{node}` slot `{slot}` failed: {reason}")]
    DriveFailed {
        node: String,
        slot: String,
        reason: String,
    },
    #[error("support-contract `{contract}` expired or invalid")]
    SupportContractInvalid { contract: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`asif_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[asif_entity::StorAttribute] = &[
    asif_entity::StorAttribute::File,
    asif_entity::StorAttribute::Object,
    asif_entity::StorAttribute::Multiprotocol,
    asif_entity::StorAttribute::Distributed,
    asif_entity::StorAttribute::Appliance,
    asif_entity::StorAttribute::Ai,
    asif_entity::StorAttribute::Hpc,
    asif_entity::StorAttribute::AllFlash,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-weka",
    category: "stor",
    vendor: "weka",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem), asif_entity::AssetKind::Storage(asif_entity::StorageKind::Bucket)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::SnapDiff, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn, asif_entity::RelationshipKind::ConnectedTo],
}}
