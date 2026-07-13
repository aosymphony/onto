//! # product-ddn-lustre-appliance
//!
//! Vendor: DDN. The **hardware appliance** facet — the
//! SFA (Storage Fusion Architecture) chassis line + ES200NVX2
//! / ES400NVX / ES7990X / etc. EXAScaler appliances. Pre-
//! integrated Lustre storage building blocks. Sister to
//! [`product-ddn-srv-lustre`] (the software / EXAScaler
//! distribution).
//!
//! Notable hardware vocabulary:
//!   - **SFA controllers** — paired controllers fronting
//!     drive enclosures (active-active).
//!   - **Drive enclosures** — JBOD shelves; SAS / NVMe
//!     mixes per appliance generation.
//!   - **Network fabric** — InfiniBand HDR / NDR or
//!     200 / 400 GbE.
//!   - **Firmware (SFAOS + EXAScaler)** — running OS
//!     versions on the controllers + EXAScaler stack
//!     version on the OSS / MDS nodes.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster / appliance pair name.
    pub cluster_name: String,
    /// Management endpoint — DDN Insight or SFA Web UI.
    pub mgmt_endpoint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("management HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("SFA controller `{controller}` failed over: {reason}")]
    ControllerFailover { controller: String, reason: String },
    #[error("drive enclosure `{enclosure}` degraded")]
    EnclosureDegraded { enclosure: String },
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
    fnas_asset::StorAttribute::Distributed,
    fnas_asset::StorAttribute::Appliance,
    fnas_asset::StorAttribute::Hpc,
    fnas_asset::StorAttribute::Ai,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-ddn-lustre",
    category: "stor",
    vendor: "ddn-lustre",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::SnapDiff, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
