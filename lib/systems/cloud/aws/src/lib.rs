//! # product-aws
//!
//! Amazon Web Services account/Organization — root identity for AWS 
//! resources; spans IAM / EC2 / S3 / RDS / VPC / Route53 / billing / 
//! Organization-level OUs.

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
    id: "ontos-cloud-aws",
    category: "cloud",
    vendor: "aws",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[],
}}
