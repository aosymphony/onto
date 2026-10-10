//! # product-qumulo-appliance
//!
//! Vendor: Qumulo Inc. The **hardware appliance** facet
//! of Qumulo Core — the P-series (Performance), C-series
//! (Capacity-balanced), and K-series (Hybrid Active
//! Archive) nodes that ship as turnkey scale-out NAS.
//! Sister product to [`product-srv-qumulo-mp-smb`] (Qumulo Core
//! software FS that runs on this appliance, or on any
//! commodity hardware in the BYO model, or on AWS / Azure /
//! GCP as Cloud Q).
//!
//! Why split: hardware-appliance vocabulary (node model,
//! firmware, drive layout, support contract) is genuinely
//! different from FS-software vocabulary (mount path,
//! quota policy, snapshot schedule).
//!
//! Notable hardware vocabulary:
//!   - **Node model** — P-345T / P-1610T / C-72T / K-432T
//!     etc. Different mixes of NVMe / SSD / HDD per
//!     generation.
//!   - **Cluster size** — minimum 3 nodes for redundancy;
//!     scales to 100s.
//!   - **Firmware (Qumulo Core OS)** — the running OS
//!     version on the appliance; same release stream as
//!     BYO + Cloud Q deployments.
//!   - **Drive failure / RMA** — Qumulo's predictive
//!     analytics flag drives before failure; RMA shipping
//!     is part of the support contract.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `qq node_state get` output).
    pub cluster_name: String,
    /// Management endpoint — typically a node FQDN or a
    /// load-balancer VIP. REST base:
    /// `https://<mgmt_endpoint>:8000`.
    pub mgmt_endpoint: String,
    /// Optional support-contract identifier for asset /
    /// lifecycle audit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("REST HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Qumulo REST returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("node `{node}` offline / unhealthy")]
    NodeUnhealthy { node: String },
    #[error("drive `{drive}` failure predicted: {reason}")]
    DriveFailurePredicted { drive: String, reason: String },
    #[error("firmware update on node `{node}` failed: {message}")]
    FirmwareUpdate { node: String, message: String },
    #[error("support-contract `{contract}` expired or invalid")]
    SupportContractInvalid { contract: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`asif_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[asif_entity::StorAttribute] = &[
    asif_entity::StorAttribute::File,
    asif_entity::StorAttribute::Distributed,
    asif_entity::StorAttribute::Appliance,
    asif_entity::StorAttribute::Enterprise,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-qumulo",
    category: "stor",
    vendor: "qumulo",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::SnapDiff, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn, asif_entity::RelationshipKind::ConnectedTo],
}}
