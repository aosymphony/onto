//! # product-aws-sns
//!
//! Vendor: AWS. Pub/sub fan-out service. Topics deliver to subscribers via HTTP/HTTPS, email, SMS, mobile push, SQS, Lambda, Kinesis, EventBridge. Standard (best-effort) + FIFO topics (since 2020). Identity is the topic ARN: `arn:aws:sns:<region>:<account-id>:<topic-name>`. Auth via AWS IAM.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// IAM access key + secret (legacy / static creds).
    AccessKey {
        access_key_id_env: String,
        secret_access_key_env: String,
    },
    /// IAM role assumed via STS — production standard.
    AssumeRole { role_arn: String },
    /// EC2 / ECS / Lambda instance profile / task role —
    /// no explicit credentials needed; the SDK picks them
    /// up from the metadata service.
    InstanceProfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TopicClass {
    #[default]
    Standard,
    Fifo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub topic_arn: String,
    pub aws_region: String,
    pub topic_class: TopicClass,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AWS API error: {0}")]
    AwsApi(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("topic `{topic_arn}` not found")]
    TopicNotFound { topic_arn: String },
    #[error("subscription confirmation timed out for `{endpoint}`")]
    SubscriptionConfirmTimeout { endpoint: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-aws-sns",
    category: "msg",
    vendor: "aws-sns",
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Queue)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
