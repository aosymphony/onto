//! # product-aws-sqs
//!
//! Vendor: AWS. Managed message-queue service launched 2006 — the original AWS service. Two queue classes: **Standard** (best-effort ordering, at-least-once) and **FIFO** (strict ordering, exactly-once via deduplication). Identity is the queue URL: `https://sqs.<region>.amazonaws.com/<account-id>/<queue-name>`. Auth via AWS IAM SigV4.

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
pub enum QueueClass {
    #[default]
    Standard,
    Fifo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub queue_url: String,
    pub aws_region: String,
    pub queue_class: QueueClass,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AWS API error: {0}")]
    AwsApi(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("queue `{queue_url}` not found / not authorised")]
    QueueNotFound { queue_url: String },
    #[error("FIFO deduplication ID conflict: {0}")]
    FifoDedupConflict(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-aws-sqs",
    category: "msg",
    vendor: "aws-sqs",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
