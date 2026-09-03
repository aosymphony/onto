//! # product-nvidia-aistore
//!
//! Vendor: NVIDIA. Product-fndn crate for **AIStore (AIS)** — the
//! open-source scale-out object store built for deep-learning
//! workloads. S3-compatible on the front, but its own cluster model
//! (proxies + targets) underneath, which is what discovery has to
//! reach for topology.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// S3 endpoint (`https://<host>:<port>`).
    pub endpoint: String,
    /// Region string the deployment answers to; many self-hosted
    /// gateways accept anything and some require `us-east-1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_key_id_env: Option<String>,
    /// Env var holding the secret — never the secret itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_access_key_env: Option<String>,
    /// Proxy (gateway) URL when it differs from the S3 endpoint —
    /// AIS separates its control plane from the data path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("S3 API returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_named_by_env_var_never_carried() {
        let c = Config {
            endpoint: "https://s3.example:9000".into(),
            access_key_id_env: Some("AO_S3_KEY".into()),
            secret_access_key_env: Some("AO_S3_SECRET".into()),
            ..Default::default()
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.contains("AO_S3_SECRET"), "the VAR NAME is config");
        assert!(!j.contains("region"), "an unset option is absent, not null");
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-nvidia-aistore",
    category: "objstor",
    vendor: "nvidia-aistore",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
