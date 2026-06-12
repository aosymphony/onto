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
/// [`fndn_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fndn_asset::StorAttribute] = &[
    fndn_asset::StorAttribute::File,
    fndn_asset::StorAttribute::Object,
    fndn_asset::StorAttribute::Multiprotocol,
    fndn_asset::StorAttribute::Distributed,
    fndn_asset::StorAttribute::Appliance,
    fndn_asset::StorAttribute::Ai,
    fndn_asset::StorAttribute::Hpc,
    fndn_asset::StorAttribute::AllFlash,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-weka",
    category: "stor",
    vendor: "weka",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem), fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Bucket)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Snapshot, fndn_asset::KnownAction::SnapDiff, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn, fndn_asset::RelationshipKind::ConnectedTo],
}}
