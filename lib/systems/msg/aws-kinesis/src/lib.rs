//! # product-aws-kinesis
//!
//! Vendor: AWS. Real-time streaming service positioned as the AWS-native Kafka. Shards (partitions) within a stream; per-shard ordering. Sister services: Kinesis Data Firehose (delivery), Kinesis Data Analytics (SQL/Flink), Kinesis Video Streams. Identity is the stream ARN. Auth via AWS IAM.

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
    pub stream_arn: String,
    pub aws_region: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Kinesis API error: {0}")]
    AwsApi(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("stream `{stream_arn}` not found")]
    StreamNotFound { stream_arn: String },
    #[error("shard `{shard_id}` iterator expired — restart from sequence number")]
    ShardIteratorExpired { shard_id: String },
    #[error("ProvisionedThroughputExceeded — back off on `{shard_id}`")]
    ThroughputExceeded { shard_id: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-aws-kinesis",
    category: "msg",
    vendor: "aws-kinesis",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
