//! # product-ddn-clt-lustre
//!
//! Vendor: DDN (DataDirect Networks). The **DDN
//! EXAScaler** software distribution — DDN's commercial
//! Lustre with hardened management tooling, performance
//! patches, and enterprise support. Distinct from
//! upstream community [`product-lnx-srv-lustre`] and from HPE's
//! [`product-hpe-srv-lustre`] distribution. Sister to
//! [`product-ddn-lustre-appliance`] (the SFA / EXAScaler
//! hardware).
//!
//! Notable EXAScaler vocabulary:
//!   - **EXAScaler version** — DDN's release stream
//!     (e.g. ES 6.x). Tracks upstream Lustre + DDN
//!     patches.
//!   - **DDN Insight / DASH** — DDN-specific monitoring +
//!     telemetry overlay; surfaces metrics not in
//!     upstream Lustre.
//!   - **HSM connector + S3 tiering** — DDN's HSM agents
//!     (Lustre HSM with S3 backend) for cold-data archive.
//!
//! Identity is the (`fsname`, MGS NID) pair — same as
//! upstream Lustre — plus an EXAScaler version for
//! capability gating.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Lustre filesystem name (e.g. `scratch`, `home`).
    pub fsname: String,
    /// MGS NID in Lustre LNet syntax.
    pub mgs_nid: String,
    /// EXAScaler version (e.g. `6.2`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exascaler_version: Option<String>,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Client,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("MGS unreachable at `{mgs_nid}`")]
    MgsUnreachable { mgs_nid: String },
    #[error("EXAScaler HSM connector failed: {message}")]
    HsmConnector { message: String },
    #[error("DDN Insight / DASH telemetry endpoint unreachable: {0}")]
    InsightUnreachable(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-ddn-clt-lustre",
    category: "fs",
    vendor: "ddn-clt-lustre",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
