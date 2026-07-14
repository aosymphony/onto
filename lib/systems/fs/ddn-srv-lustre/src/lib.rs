//! # product-ddn-srv-lustre
//!
//! Vendor: DDN. The DDN **EXAScaler** cluster server side
//! — DDN's commercial Lustre server stack (MGS / MDS-MDT
//! / OSS-OST nodes) plus the EXAScaler-only management +
//! telemetry overlay. Sister to
//! [`product-ddn-clt-lustre`] (the mount-side) and to
//! [`product-ddn-lustre-appliance`] (the SFA / EXAScaler
//! hardware appliance facet).
//!
//! Notable EXAScaler server-side surface beyond upstream
//! Lustre:
//!   - **DDN Insight / DASH** — DDN-only monitoring +
//!     telemetry endpoints; surfaces metrics not in upstream.
//!   - **HSM connector + S3 tiering** — DDN-supported
//!     copytool with an S3 archive backend.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub fsname: String,
    pub mgs_nid: String,
    /// EXAScaler version (e.g. `6.2`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exascaler_version: Option<String>,
    /// DDN Insight / DASH telemetry endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insight_endpoint: Option<String>,
    /// SSH endpoint for cluster admin operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_endpoint: Option<String>,
}

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Tiering,
    fnas_asset::FsAttribute::Hpc,
    fnas_asset::FsAttribute::Ai,
    fnas_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lctl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LctlFailed {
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
    #[error("OST `{ost}` offline / read-only")]
    OstOffline { ost: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-ddn-srv-lustre",
    category: "fs",
    vendor: "ddn-srv-lustre",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
