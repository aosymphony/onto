//! # product-aws-eventbridge
//!
//! Vendor: AWS. Event-routing bus that matches events against rules and routes to targets. Default bus per account + custom buses + partner buses (third-party SaaS event sources). Schema Registry subsystem for typed events. Identity is the event-bus ARN. Auth via AWS IAM.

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub event_bus_arn: String,
    pub aws_region: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AWS API error: {0}")]
    AwsApi(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("event bus `{event_bus_arn}` not found")]
    EventBusNotFound { event_bus_arn: String },
    #[error("rule `{rule}` evaluation failed: {message}")]
    RuleEvaluation { rule: String, message: String },
    #[error("schema-registry error: {0}")]
    SchemaRegistry(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-aws-eventbridge",
    category: "msg",
    vendor: "aws-eventbridge",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
