//! # product-vast-appliance
//!
//! Vendor: VAST Data. The **hardware appliance** facet of
//! the VAST Data Platform — the DASE chassis (Disaggregated
//! Shared Everything: stateless CNodes in front of shared
//! NVMe DBoxes via NVMe-oF). Sister product to
//! [`product-lnx-srv-vastfs`] (the software FS layer that runs on
//! this hardware).
//!
//! Why split: the hardware-appliance vocabulary
//! (chassis model, firmware, RMA serials, support contract)
//! is genuinely different from the FS-software vocabulary
//! (mount path, view, snapshot policy). Both products coexist
//! on the same physical box but address different consumer
//! concerns — asset / lifecycle / hardware management on this
//! side; data / FS / backup on the [`product-lnx-srv-vastfs`] side.
//!
//! Notable hardware vocabulary:
//!   - **Chassis model** — Ceres-10 / -20 / -30, Lightspeed
//!     CRP / CKW, etc. Different generations have different
//!     CNode/DBox capacities + NVMe densities.
//!   - **CNodes / DBoxes** — count of each in the cluster;
//!     CNodes are the stateless protocol-handler servers,
//!     DBoxes hold the NVMe drives.
//!   - **Firmware** — versioned per chassis component
//!     (CNode OS, DBox firmware, NVMe drive firmware,
//!     fabric switch firmware).
//!   - **Support contract** — VAST sells appliances under
//!     subscription; the contract identity gates entitlement
//!     to firmware updates + RMA service.
//!
//! Identity is the (cluster_name, mgmt_endpoint) pair —
//! same as the SW side, but the vocabulary scoped here is
//! hardware-asset.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches the VMS UI cluster identity).
    pub cluster_name: String,
    /// VMS (VAST Management Service) endpoint —
    /// `https://<host>/api`.
    pub mgmt_endpoint: String,
    /// Optional support-contract identifier for asset /
    /// lifecycle audit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("VMS HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("VMS returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("CNode `{cnode}` offline / unhealthy")]
    CNodeUnhealthy { cnode: String },
    #[error("DBox `{dbox}` degraded: {reason}")]
    DBoxDegraded { dbox: String, reason: String },
    #[error("firmware update on `{component}` failed: {message}")]
    FirmwareUpdate { component: String, message: String },
    #[error("support-contract `{contract}` expired or invalid")]
    SupportContractInvalid { contract: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`fnas_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fnas_asset::StorAttribute] = &[
    fnas_asset::StorAttribute::File,
    fnas_asset::StorAttribute::Object,
    fnas_asset::StorAttribute::Multiprotocol,
    fnas_asset::StorAttribute::Distributed,
    fnas_asset::StorAttribute::Appliance,
    fnas_asset::StorAttribute::Ai,
    fnas_asset::StorAttribute::Enterprise,
    fnas_asset::StorAttribute::AllFlash,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-vast",
    category: "stor",
    vendor: "vast",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem), fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Bucket)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::SnapDiff, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
