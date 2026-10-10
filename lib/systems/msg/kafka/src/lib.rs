//! # product-kafka
//!
//! Vendor: Apache Software Fndn. The dominant
//! distributed event-streaming platform — log-structured
//! pub/sub with strong ordering + replay semantics.
//! Commercial steward / managed-service: **Confluent**.
//!
//! Notable Kafka vocabulary:
//!   - **Cluster** — set of brokers identified by
//!     `bootstrap.servers` (a comma-separated host:port
//!     list); broker discovery happens at connect time.
//!   - **Topic** — partitioned ordered log; the unit of
//!     pub/sub addressing.
//!   - **Partition** — within a topic, the unit of
//!     ordering + replication. Per-partition offsets.
//!   - **Consumer group** — coordinated set of consumers
//!     that share partition assignment + offset state.
//!   - **Offsets** — per-(topic, partition, consumer-group)
//!     position; backed up via `__consumer_offsets`
//!     internal topic or external offset stores.
//!   - **Schema Registry** (Confluent) — separate REST
//!     service holding Avro / Protobuf / JSON schemas per
//!     topic; backup tooling targeting schema-bound topics
//!     must capture this alongside topic data.
//!
//! Auth (the SASL mechanism enum):
//!   - **PLAINTEXT** — no auth, dev-only.
//!   - **SASL/PLAIN** — simple username + password over
//!     TLS.
//!   - **SASL/SCRAM-SHA-256 / 512** — challenge-response.
//!   - **SASL/GSSAPI** — Kerberos, common in enterprise.
//!   - **SASL/OAUTHBEARER** — OAuth2 bearer tokens.
//!   - **mTLS** — client certificate as identity.
//!
//! Backup model:
//!   - **Topic data** — `kafka-console-consumer` or
//!     vendor tools (MirrorMaker 2, Confluent Replicator,
//!     uReplicator) for cross-cluster mirroring;
//!     point-in-time backup is harder (Kafka is
//!     log-structured — there's no native snapshot).
//!   - **Topic + ACL config** — captured via
//!     `kafka-topics --describe` / `kafka-acls --list`.
//!   - **Schema Registry** — REST API.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth — dev / single-tenant clusters only.
    Plaintext,
    /// Simple username + password over TLS.
    SaslPlain {
        username: String,
        password_env: String,
    },
    /// Challenge-response SHA-256 or SHA-512 variant.
    SaslScram {
        username: String,
        password_env: String,
        /// `SCRAM-SHA-256` or `SCRAM-SHA-512`.
        mechanism: String,
    },
    /// Kerberos — common in enterprise. Service principal
    /// is typically `kafka/_HOST@<REALM>`.
    SaslGssapi {
        principal: String,
        keytab: PathBuf,
        service_name: String,
    },
    /// OAuth2 bearer (e.g. via Keycloak, Okta).
    SaslOauthBearer { token_env: String },
    /// Client certificate as identity.
    Mtls {
        client_cert: PathBuf,
        client_key: PathBuf,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Comma-separated `host:port` list — brokers to bootstrap
    /// against (the rest are discovered at connect time).
    pub bootstrap_servers: String,
    pub auth: Auth,
    /// Optional Schema Registry base URL (Confluent + others).
    /// Required when targeting topics with Avro / Protobuf
    /// schemas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_registry_url: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Kafka client error: {0}")]
    Client(String),
    #[error("auth / SASL handshake failed: {0}")]
    Auth(String),
    #[error("topic `{topic}` not found / not authorised")]
    TopicNotFound { topic: String },
    #[error("partition `{topic}-{partition}` unavailable: {message}")]
    PartitionUnavailable {
        topic: String,
        partition: i32,
        message: String,
    },
    #[error("consumer group `{group}` rebalancing — retry shortly")]
    GroupRebalancing { group: String },
    #[error("schema-registry error at `{endpoint}`: {message}")]
    SchemaRegistry { endpoint: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-kafka",
    category: "msg",
    vendor: "kafka",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
