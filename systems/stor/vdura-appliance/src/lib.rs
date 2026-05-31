//! # product-vdura-appliance
//!
//! Vendor: VDURA (formerly Panasas, rebranded 2024). The
//! **hardware appliance** facet of the VDURA Data
//! Platform — director nodes + storage nodes shipped as
//! turnkey HPC / AI parallel storage. Sister product to
//! [`product-lnx-srv-vdura-mp-smb`] (PanFS software FS that runs on
//! this appliance).
//!
//! Notable hardware vocabulary:
//!   - **Director nodes** — host the realm management +
//!     metadata services. Typically deployed in pairs for
//!     HA.
//!   - **Storage nodes** — host the actual data; serve
//!     parallel object access to DirectFlow clients +
//!     proxy NFS / SMB through gateway services.
//!   - **Network RAID** — cross-storage-node erasure
//!     coding (rather than per-node RAID) — the basis for
//!     VDURA's resilience story. Configurable widths.
//!   - **PanFS version** — the running OS / FS version on
//!     the appliance.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Realm director hostname / management endpoint.
    pub realm_director: String,
    /// Realm name (cluster-wide management domain).
    pub realm: String,
    /// Optional support-contract identifier for asset /
    /// lifecycle audit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("director CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    DirectorCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("realm director `{realm_director}` unreachable")]
    DirectorUnreachable { realm_director: String },
    #[error("storage node `{node}` offline / unhealthy")]
    StorageNodeUnhealthy { node: String },
    #[error("Network RAID rebuild on `{node}` failed: {message}")]
    NetworkRaidRebuild { node: String, message: String },
    #[error("PanFS version mismatch across realm: {detail}")]
    VersionMismatch { detail: String },
    #[error("support-contract `{contract}` expired or invalid")]
    SupportContractInvalid { contract: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`foundation_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[foundation_asset::StorAttribute] = &[
    foundation_asset::StorAttribute::File,
    foundation_asset::StorAttribute::Distributed,
    foundation_asset::StorAttribute::Appliance,
    foundation_asset::StorAttribute::Hpc,
    foundation_asset::StorAttribute::Ai,
];
