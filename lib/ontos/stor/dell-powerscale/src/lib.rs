//! # product-onefs-appliance
//!
//! Vendor: Dell Technologies. The **hardware appliance**
//! facet of Dell **PowerScale** (formerly EMC Isilon). The
//! F-series (all-flash), H-series (hybrid), A-series
//! (archive) node lines that ship as turnkey scale-out
//! NAS chassis. Sister product to [`product-onefs`]
//! (OneFS software FS that runs on this appliance).
//!
//! Notable hardware vocabulary:
//!   - **Node series** — F600 / F900 / H700 / A300 / etc.
//!     Different IOPS / capacity / drive mixes per series.
//!   - **Cluster size** — minimum 3 nodes; SmartPools
//!     mixes node types within a single namespace for
//!     ILM tiering.
//!   - **InfiniBand / Ethernet back-end** — older clusters
//!     ran IB; PowerScale F900+ moved to 100GbE Ethernet
//!     back-end.
//!   - **Firmware (OneFS version)** — running OS version
//!     across the cluster; rolling upgrades supported.
//!   - **Drive Bays** — per-node bay layout; PowerScale's
//!     RMA workflow walks operators through bay-targeted
//!     drive replacement.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `isi cluster identity view`).
    pub cluster_name: String,
    /// Management endpoint — typically a SmartConnect VIP
    /// or a node FQDN.
    pub mgmt_endpoint: String,
    /// Optional support-contract identifier for asset /
    /// lifecycle audit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("PAPI HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("PAPI returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("node `{node}` offline / unhealthy")]
    NodeUnhealthy { node: String },
    #[error("drive in node `{node}` bay `{bay}` failed: {reason}")]
    DriveFailed { node: String, bay: String, reason: String },
    #[error("OneFS version mismatch across cluster — rolling upgrade in progress: {detail}")]
    VersionMismatch { detail: String },
    #[error("support-contract `{contract}` expired or invalid")]
    SupportContractInvalid { contract: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`fnas_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fnas_asset::StorAttribute] = &[
    fnas_asset::StorAttribute::File,
    fnas_asset::StorAttribute::Distributed,
    fnas_asset::StorAttribute::Appliance,
    fnas_asset::StorAttribute::Enterprise,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-dell-powerscale",
    category: "stor",
    vendor: "dell-powerscale",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::SnapDiff, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
