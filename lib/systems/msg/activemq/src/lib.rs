//! # product-activemq
//!
//! Vendor: Apache Software Fndn. **ActiveMQ** —
//! Java-based message broker with two distinct codebases:
//!
//!   - **ActiveMQ Classic (5.x)** — the original (since
//!     2004). Multi-protocol (OpenWire native + AMQP +
//!     STOMP + MQTT). KahaDB persistence. Maintenance-mode
//!     status.
//!   - **ActiveMQ Artemis (formerly HornetQ)** — modern
//!     rewrite (since 2014, after Red Hat HornetQ
//!     contribution). Multi-protocol with the same wire
//!     surface. Better throughput. Active development.
//!     Forms the basis for **Red Hat AMQ Broker**.
//!
//! Both share the broker model + JMS-first vocabulary;
//! they share the [`Edition`] enum here so dispatch can
//! discriminate. The wire-protocol surfaces overlap
//! enough that backup tooling can target both with the
//! same JMS-flavoured Config.
//!
//! Notable ActiveMQ vocabulary:
//!   - **Broker** — the unit of management. Identified by
//!     a broker name (`localhost` is the default Classic
//!     broker name; arbitrary string for Artemis).
//!   - **Queues + Topics** — JMS primitives (point-to-point
//!     vs pub/sub).
//!   - **Virtual destinations** (Classic) — fan-out from
//!     a virtual topic to per-consumer queues.
//!   - **Network of brokers** (Classic) / **Cluster
//!     connections** (Artemis) — broker-to-broker
//!     forwarding for scale.
//!   - **Persistence** — KahaDB (Classic) or
//!     append-only journal + paged messages (Artemis).
//!     The on-disk format diverges; backup tooling must
//!     treat them differently.
//!   - **Web Console / Jolokia** — JMX + REST mgmt at
//!     `:8161/api/jolokia`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// ActiveMQ Classic (5.x) — KahaDB persistence,
    /// maintenance-mode upstream.
    #[default]
    Classic,
    /// ActiveMQ Artemis — modern rewrite, basis for
    /// Red Hat AMQ Broker.
    Artemis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth — single-tenant / dev.
    None,
    /// Username + password (plain or via the JAAS / Simple
    /// authentication plugin).
    UserPassword {
        username: String,
        password_env: String,
    },
    /// JAAS plugin with named login module (LDAP /
    /// Kerberos / file-based realm).
    Jaas { login_module: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Broker URL — `tcp://host:61616` (OpenWire),
    /// `amqp://host:5672`, `mqtt://host:1883`, `stomp://host:61613`,
    /// or a failover URL like `failover:(tcp://h1:61616,tcp://h2:61616)`.
    pub broker_url: String,
    /// Broker name (matches `BrokerName` JMX attribute).
    /// `localhost` for the default Classic broker name.
    pub broker_name: String,
    pub edition: Edition,
    pub auth: Auth,
    /// Optional Jolokia / Web Console endpoint for REST
    /// admin operations — `http://host:8161/api/jolokia`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jolokia_url: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("broker connection failed: {0}")]
    BrokerConnection(String),
    #[error("auth handshake failed: {0}")]
    Auth(String),
    #[error("Jolokia REST HTTP {status}: {message}")]
    Jolokia { status: u16, message: String },
    #[error("destination `{destination}` not found / no permission")]
    DestinationNotFound { destination: String },
    #[error("KahaDB / journal corrupt at `{path}`: {message}")]
    PersistenceCorrupt { path: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-activemq",
    category: "msg",
    vendor: "activemq",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Queue)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
