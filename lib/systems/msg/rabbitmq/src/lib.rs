//! # product-rabbitmq
//!
//! Vendor: Broadcom (formerly VMware → Pivotal → Broadcom).
//! The mainstream open-source AMQP 0.9.1 broker, with
//! native MQTT / STOMP / AMQP 1.0 plugins. Older + simpler
//! than Kafka; queue / exchange / binding routing model
//! rather than log-structured topics.
//!
//! Notable RabbitMQ vocabulary:
//!   - **Vhost** (virtual host) — namespace partition. The
//!     unit of multi-tenant isolation; queues / exchanges
//!     live within a vhost.
//!   - **Exchange** — routing primitive (direct / topic /
//!     fanout / headers). Producers publish to exchanges,
//!     not directly to queues.
//!   - **Queue** — message store; bound to one or more
//!     exchanges. Durable / transient; classic / quorum
//!     (Raft-replicated, since 3.8) / stream (log-shaped,
//!     Kafka-like, since 3.9).
//!   - **Binding** — routing rule between exchange + queue.
//!   - **Consumer** — subscribed to a queue; acks per
//!     message (or per-batch).
//!   - **Federation / Shovel** — cross-broker replication
//!     mechanisms (federation = pull-based binding,
//!     shovel = push-based message-by-message).
//!
//! Backup model:
//!   - **Definitions export** — `rabbitmqctl export_definitions`
//!     captures vhosts / users / permissions / exchanges /
//!     queues / bindings / policies. Restore via
//!     `import_definitions`. Doesn't include message bodies.
//!   - **Messages** — RabbitMQ has no native message-body
//!     backup; canonical approach is consume-and-republish
//!     (federation / shovel / a custom drain consumer) to
//!     a backup broker, OR snapshot the underlying
//!     mnesia / quorum-queue raft data on disk.
//!   - **Management API** — REST at
//!     `https://<broker>:15672/api/...` — same data as
//!     `rabbitmqctl` but accessible without shell access.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as ManagementAuth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Comma-separated `host:port` list of brokers (cluster
    /// nodes — clients pick one and discover others on
    /// rebalance).
    pub bootstrap_brokers: String,
    /// AMQP virtual host (`/` is the default unscoped vhost).
    #[serde(default = "default_vhost")]
    pub vhost: String,
    /// AMQP username + password for data-plane connections.
    pub username: String,
    #[serde(default, skip_serializing)]
    pub password: String,
    /// Management API endpoint base — typically
    /// `https://<broker>:15672`. Required for definitions
    /// export / queue stats.
    #[serde(default)]
    pub management_endpoint: Option<String>,
    /// Management API auth (often the same credentials as
    /// AMQP, but the management plugin allows separate
    /// users + tags).
    #[serde(default)]
    pub management_auth: Option<ManagementAuth>,
}

fn default_vhost() -> String {
    "/".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AMQP error: {0}")]
    Amqp(String),
    #[error("management API HTTP {status}: {message}")]
    Management { status: u16, message: String },
    #[error("auth error: {0}")]
    Auth(String),
    #[error("vhost `{vhost}` not found / no permission")]
    VhostNotFound { vhost: String },
    #[error("queue `{queue}` not found in vhost `{vhost}`")]
    QueueNotFound { vhost: String, queue: String },
    #[error("definitions export failed: {0}")]
    DefinitionsExport(String),
    #[error("malformed config: {0}")]
    Config(String),
}



// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-rabbitmq",
    category: "msg",
    vendor: "rabbitmq",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "/".into();
        assert_eq!(default_vhost(), expect);
    }
}
