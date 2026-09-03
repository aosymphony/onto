//! # product-nats
//!
//! Vendor: Synadia (commercial steward) + CNCF (project
//! governance). Lightweight pub/sub built around the
//! NATS protocol — single binary, very low operational
//! footprint compared to Kafka / RabbitMQ. **JetStream**
//! is the optional persistence layer (added 2020) that
//! gives Kafka-like log-structured streams + KV / object
//! buckets.
//!
//! Notable NATS vocabulary:
//!   - **Account** — multi-tenant namespace (separate
//!     subject space, separate JetStream limits, separate
//!     auth).
//!   - **Subject** — hierarchical topic-like address
//!     (`orders.us.created`, `orders.us.*`,
//!     `orders.>`).
//!   - **Stream** (JetStream) — persistent message store
//!     bound to a subject set; the JetStream analog of a
//!     Kafka topic.
//!   - **Consumer** (JetStream) — durable / ephemeral
//!     subscription that tracks delivery state per
//!     stream. Push or pull.
//!   - **KV bucket** (JetStream KV) — key-value store
//!     atop a stream; ttl + history per key.
//!   - **Object bucket** (JetStream Object Store) —
//!     blob store atop a stream.
//!   - **Leaf node** — edge node connecting to a hub
//!     cluster; common in IoT / multi-region topologies.
//!
//! Backup model:
//!   - **Stream snapshots** — `nats stream backup`
//!     produces a portable archive of stream config +
//!     messages. `nats stream restore` rebuilds.
//!   - **Account / config** — `nats account info` +
//!     `nsc` for nkey / JWT-based auth setup.
//!   - **KV / Object buckets** — backed up via the
//!     underlying stream backup; the higher-level
//!     primitives reproduce on restore.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth — single-tenant clusters only.
    None,
    /// Static username + password.
    UserPassword {
        username: String,
        password_env: String,
    },
    /// Static token.
    Token { token_env: String },
    /// **NKey** — Ed25519-based public-key auth (NATS-
    /// native). Operator generates a seed; client signs
    /// the server's nonce challenge.
    NKey { seed_env: String },
    /// **JWT** — decentralised auth model (NATS 2.0+).
    /// Client presents a JWT signed by an account that
    /// chains to a trusted operator. The seed_env signs
    /// the connect challenge.
    Jwt {
        jwt_env: String,
        seed_env: String,
    },
    /// Mutual TLS with client certificate.
    Mtls {
        client_cert: PathBuf,
        client_key: PathBuf,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Comma-separated `nats://host:port` URL list (cluster
    /// nodes — clients pick one and discover others).
    pub servers: String,
    /// NATS account (multi-tenant namespace). None = the
    /// default `$G` global account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("NATS client error: {0}")]
    Client(String),
    #[error("auth handshake failed: {0}")]
    Auth(String),
    #[error("stream `{stream}` not found in account `{account}`")]
    StreamNotFound { account: String, stream: String },
    #[error("consumer `{consumer}` on stream `{stream}` not found")]
    ConsumerNotFound { stream: String, consumer: String },
    #[error("JetStream not enabled on cluster")]
    JetStreamNotEnabled,
    #[error("KV bucket `{bucket}` not found")]
    KvBucketNotFound { bucket: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-nats",
    category: "msg",
    vendor: "nats",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Queue)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
