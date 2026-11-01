//! # product-alibaba-cloud
//!
//! Alibaba Cloud account — Asia-dominant public cloud; ECS / OSS / RDS / 
//! VPC / RAM-based identity. APIs at <region>.aliyuncs.com.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub account_id: String,
    pub auth_credentials_env: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP / API error: {0}")]
    Api(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cloud-alibaba-cloud",
    category: "cloud",
    vendor: "alibaba-cloud",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[],
}}
