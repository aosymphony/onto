//! # product-aws-cognito
//!
//! AWS Cognito. Two distinct services: User Pools (IdP for app users) + 
//! Identity Pools (federated identity for AWS-resource access). User 
//! Pool ID + AWS region as identity. Auth via AWS IAM SigV4. Notable: 
//! User Pool / App Client / Identity Pool / Lambda Triggers / Federated 
//! Identities (SAML/OIDC/Social).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    AccessKey { access_key_id_env: String, secret_access_key_env: String },
    AssumeRole { role_arn: String },
    InstanceProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub aws_region: String,
    /// User Pool ID (`<region>_<id>`).
    pub user_pool_id: String,
    /// Optional Identity Pool ID for federated AWS access.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_pool_id: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("aws-cognito API returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("rate limit hit on `{endpoint}` — retry after {retry_after_secs}s")]
    RateLimit { endpoint: String, retry_after_secs: u64 },
    #[error("user `{user}` not found")]
    UserNotFound { user: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-idp-aws-cognito",
    category: "idp",
    vendor: "aws-cognito",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[],
}}
