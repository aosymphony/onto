//! # product-ibm-mq
//!
//! Vendor: IBM. The grand-daddy of enterprise message
//! queueing — originated as **MQSeries** in 1993,
//! rebranded **WebSphere MQ** in 2002, then just **IBM MQ**
//! in 2014. Ubiquitous in financial-services / telco /
//! public-sector estates that standardised on it in the
//! 90s and never moved off.
//!
//! Notable IBM MQ vocabulary:
//!   - **Queue Manager (QMgr)** — the unit of management.
//!     Each QMgr hosts queues + topics + channels + auth
//!     records. Identified by name (e.g. `QM1`, `PROD.QM`).
//!   - **Queue** — local, alias, remote, or model. Local
//!     is the actual store; the others are routing
//!     primitives.
//!   - **Topic** — pub/sub primitive (added later;
//!     coexists with the original queue model).
//!   - **Channel** — the inter-QMgr / client connection
//!     pipe. Sender / receiver / requester / server /
//!     client-connection / server-connection types;
//!     SSL/TLS + SASL on top.
//!   - **Cluster** — set of QMgrs that share a queue
//!     namespace; clustered queues distribute load
//!     across members.
//!   - **AMS (Advanced Message Security)** — per-message
//!     signing + encryption.
//!   - **MFTR (Managed File Transfer)** — the file-transfer
//!     overlay (formerly WebSphere MQ FTE).
//!
//! Backup model:
//!   - **Definitions backup** — `dmpmqcfg` produces a
//!     `runmqsc`-replayable script of all QMgr objects
//!     (queues, topics, channels, auth records, etc.).
//!     Restore via `runmqsc < script`.
//!   - **Message data** — no native point-in-time backup;
//!     canonical approach is QMgr filesystem snapshot
//!     while the QMgr is stopped, OR consume-and-republish
//!     via a dedicated drain channel.
//!   - **AMS keystore** — separate backup; cert chain +
//!     private keys live in a JKS / KDB keystore at
//!     `<MQ data>/ssl/`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Connection auth-info via username + password.
    UserPassword {
        username: String,
        password_env: String,
    },
    /// Mutual TLS via the QMgr's keystore. Channel must
    /// have SSLCAUTH(REQUIRED).
    Mtls {
        keystore_path: PathBuf,
        keystore_password_env: String,
        certificate_label: String,
    },
    /// SASL via Authorisation Service plugin (Kerberos,
    /// OAuth, custom). Less common; enterprise-specific.
    Sasl { mechanism: String, principal: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Queue Manager name (e.g. `QM1`, `PROD.QM`). Matches
    /// the `QMNAME` everywhere in MQ vocabulary.
    pub queue_manager: String,
    /// Connection name — `host(port)` format
    /// (e.g. `mq.example.com(1414)`). Multiple comma-
    /// separated entries form a connection name list.
    pub connection_name: String,
    /// Server-Connection (SVRCONN) channel name on the
    /// QMgr that this client uses (e.g. `SYSTEM.DEF.SVRCONN`,
    /// `APP.SVRCONN`).
    pub channel: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("MQ client error: {0}")]
    MqClient(String),
    #[error("MQRC code {mqrc} ({mqrc_name}): {message}")]
    MqReason {
        mqrc: i32,
        mqrc_name: String,
        message: String,
    },
    #[error("queue manager `{queue_manager}` unreachable / not running")]
    QueueManagerUnreachable { queue_manager: String },
    #[error("channel `{channel}` not authorised for the supplied identity")]
    ChannelNotAuthorised { channel: String },
    #[error("queue `{queue}` not found on `{queue_manager}`")]
    QueueNotFound {
        queue_manager: String,
        queue: String,
    },
    #[error("dmpmqcfg failed ({phase}): exit={exit_code}, stderr={stderr}")]
    DmpmqcfgFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-ibm-mq",
    category: "msg",
    vendor: "ibm-mq",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Queue)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
