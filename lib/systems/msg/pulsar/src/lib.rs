//! # product-pulsar
//!
//! Vendor: Apache Software Fndn. Originated at
//! Yahoo, donated to ASF in 2016. Commercial steward /
//! managed-service: **StreamNative**. Multi-tenant
//! pub/sub + streaming with a separation between brokers
//! (compute) and bookies (storage on Apache BookKeeper) —
//! more cloud-native architecture than Kafka's per-broker
//! storage.
//!
//! Notable Pulsar vocabulary:
//!   - **Tenant** — top-level multi-tenant namespace.
//!   - **Namespace** — `<tenant>/<namespace>` — the unit
//!     of policy (retention, replication, deduplication,
//!     backlog quotas).
//!   - **Topic** — `persistent://<tenant>/<namespace>/<topic>`
//!     or `non-persistent://...`. Partitioned topics get
//!     a `-partition-N` suffix per partition.
//!   - **Subscription** — Pulsar's broker-side subscription
//!     tracks position per consumer group (Kafka-like).
//!     Modes: Exclusive, Shared, Failover, Key_Shared.
//!   - **Schema Registry** — built-in (per-topic schema,
//!     unlike Confluent's separate service for Kafka).
//!   - **Geo-replication** — per-namespace, configurable
//!     to one or more remote clusters; built-in (no
//!     MirrorMaker required).
//!   - **Functions / IO** — Pulsar Functions = serverless
//!     compute on the broker; Pulsar IO = source / sink
//!     connectors. Both have backup-relevant config.
//!
//! Backup model:
//!   - **Topic data** — `pulsar-admin topics …` for
//!     metadata + retention / backlog config; data backup
//!     via tiered-storage offload (S3 / GCS / Azure Blob)
//!     or geo-replication to a backup cluster.
//!   - **BookKeeper** — the underlying Apache BookKeeper
//!     ledger storage; per-bookie disk snapshot is a
//!     low-level option.
//!   - **Tenant / namespace policies** — `pulsar-admin
//!     namespaces get-policies` JSON dump.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth.
    None,
    /// JWT bearer token.
    Token { token_env: String },
    /// OAuth2 client-credentials (StreamNative Cloud,
    /// Kafkaesque, etc.).
    OAuth2 {
        issuer_url: String,
        client_id: String,
        client_secret_env: String,
        audience: String,
    },
    /// Mutual TLS.
    Mtls {
        client_cert: PathBuf,
        client_key: PathBuf,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Pulsar service URL — `pulsar://broker:6650` or
    /// `pulsar+ssl://broker:6651` for TLS.
    pub service_url: String,
    /// Admin REST URL — `http://broker:8080` or
    /// `https://broker:8443`. Used for namespace / topic /
    /// subscription admin operations.
    pub admin_url: String,
    /// Tenant name. None = a multi-tenant scope or
    /// admin-level operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// Namespace within the tenant (`tenant/namespace`).
    /// None = tenant-wide operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Pulsar client error: {0}")]
    Client(String),
    #[error("admin REST HTTP {status}: {message}")]
    Admin { status: u16, message: String },
    #[error("auth handshake failed: {0}")]
    Auth(String),
    #[error("tenant `{tenant}` not found")]
    TenantNotFound { tenant: String },
    #[error("namespace `{namespace}` not found in tenant `{tenant}`")]
    NamespaceNotFound { tenant: String, namespace: String },
    #[error("topic `{topic}` not found / not authorised")]
    TopicNotFound { topic: String },
    #[error("subscription `{subscription}` not found on topic `{topic}`")]
    SubscriptionNotFound {
        topic: String,
        subscription: String,
    },
    #[error("BookKeeper ledger error: {0}")]
    BookKeeper(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-pulsar",
    category: "msg",
    vendor: "pulsar",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
