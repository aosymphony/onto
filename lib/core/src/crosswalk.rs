//! Crosswalk from an ontos to the standards an evaluator holds a
//! vocabulary against:
//!
//! * OpenTelemetry semantic conventions — the value of `db.system.name`
//!   (databases, caches), `messaging.system` (message brokers) or
//!   `cloud.provider` (clouds) a telemetry signal about the product carries;
//! * DMTF CIM — the class a management profile models the product as;
//! * CSDM — the ServiceNow CMDB configuration-item class the product is
//!   recorded as.
//!
//! The OpenTelemetry value is per product; CIM and CSDM are per category,
//! with the product classes where the standard has one. `None` says the
//! standard has no fitting name — never a guess. The names follow the
//! published standards; a spot-check against their current release is due
//! before external use.

use crate::OntosType;

/// An OpenTelemetry attribute and the value it takes for one product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtelName {
    /// `db.system.name`, `messaging.system` or `cloud.provider`.
    pub attribute: &'static str,
    pub value: &'static str,
}

/// Where one ontos stands in the standards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crosswalk {
    pub otel: Option<OtelName>,
    /// The DMTF CIM class.
    pub cim_class: Option<&'static str>,
    /// The CSDM / ServiceNow CMDB class (table name).
    pub csdm_class: Option<&'static str>,
}

/// The product segment of an id: `ontos-db-pg-aurora` in `db` →
/// `pg-aurora`. Where the id's first segment is not the category
/// (`ontos-virt-vsphere` in `vm`), that segment is dropped.
fn product<'a>(o: &'a OntosType) -> &'a str {
    let rest = o.id.strip_prefix("ontos-").unwrap_or(o.id);
    match rest.strip_prefix(o.category).and_then(|r| r.strip_prefix('-')) {
        Some(p) => p,
        None => rest.split_once('-').map(|(_, p)| p).unwrap_or(rest),
    }
}

/// Whether `product` is `stem` or `stem-…`.
fn is(product: &str, stem: &str) -> bool {
    product == stem || product.strip_prefix(stem).is_some_and(|r| r.starts_with('-'))
}

fn otel(o: &OntosType) -> Option<OtelName> {
    let p = product(o);
    let db = |value| Some(OtelName { attribute: "db.system.name", value });
    let msg = |value| Some(OtelName { attribute: "messaging.system", value });
    let cloud = |value| Some(OtelName { attribute: "cloud.provider", value });
    match o.category {
        "db" => {
            if is(p, "pg") || is(p, "edb-epas") || is(p, "greenplum") {
                db("postgresql")
            } else if is(p, "mysql") {
                db("mysql")
            } else if is(p, "mariadb") {
                db("mariadb")
            } else if is(p, "mssql") {
                db("microsoft.sql_server")
            } else if is(p, "ora") {
                db("oracle.db")
            } else if is(p, "db2") {
                db("ibm.db2")
            } else if is(p, "informix") {
                db("ibm.informix")
            } else if is(p, "mongodb") {
                db("mongodb")
            } else if is(p, "sap-hana") {
                db("sap.hana")
            } else if is(p, "maxdb") {
                db("sap.maxdb")
            } else if is(p, "cassandra") {
                db("cassandra")
            } else {
                // a SQL database the conventions do not name (SAP ASE)
                db("other_sql")
            }
        }
        "cache" => match p {
            "redis" | "keydb" | "dragonfly" | "azure-cache-for-redis" | "aws-memorydb" | "gcp-memorystore" => db("redis"),
            "memcached" => db("memcached"),
            // the engine is chosen per cluster (ElastiCache) or has no name (Hazelcast)
            _ => None,
        },
        "msg" => match p {
            "activemq" => msg("activemq"),
            "aws-sqs" => msg("aws_sqs"),
            "aws-sns" => msg("aws.sns"),
            "azure-event-grid" => msg("eventgrid"),
            "azure-event-hubs" => msg("eventhubs"),
            "azure-service-bus" => msg("servicebus"),
            "gcp-pubsub" => msg("gcp_pubsub"),
            "kafka" => msg("kafka"),
            "pulsar" => msg("pulsar"),
            "rabbitmq" => msg("rabbitmq"),
            _ => None,
        },
        "cloud" => match p {
            "aws" => cloud("aws"),
            "azure" => cloud("azure"),
            "gcp" => cloud("gcp"),
            "alibaba-cloud" => cloud("alibaba_cloud"),
            "ibm-cloud" => cloud("ibm_cloud"),
            "oci" => cloud("oracle_cloud"),
            _ => None,
        },
        _ => None,
    }
}

fn cim(o: &OntosType) -> Option<&'static str> {
    match o.category {
        "db" => Some("CIM_DatabaseSystem"),
        "fs" => Some("CIM_FileSystem"),
        // an array, a hypervisor host, a switch: a computer system with a dedicated role
        "stor" | "vm" | "net" | "fc" | "stor-net" => Some("CIM_ComputerSystem"),
        // a fabric is an administrative domain (SMI-S Fabric profile)
        "fabric" => Some("CIM_AdminDomain"),
        "objstor" | "ctr" | "cloud" | "test" => None,
        // software products: the application model
        _ => Some("CIM_ApplicationSystem"),
    }
}

fn csdm(o: &OntosType) -> Option<&'static str> {
    let p = product(o);
    match o.category {
        "db" => Some(if is(p, "pg") {
            "cmdb_ci_db_postgresql_instance"
        } else if is(p, "mysql") {
            "cmdb_ci_db_mysql_instance"
        } else if is(p, "mssql") {
            "cmdb_ci_db_mssql_instance"
        } else if is(p, "ora") {
            "cmdb_ci_db_ora_instance"
        } else if is(p, "db2") {
            "cmdb_ci_db_db2_instance"
        } else if is(p, "mongodb") {
            "cmdb_ci_db_mongodb_instance"
        } else if is(p, "ase") {
            "cmdb_ci_db_syb_instance"
        } else {
            "cmdb_ci_db_instance"
        }),
        "fs" => Some("cmdb_ci_file_system"),
        "stor" => Some("cmdb_ci_storage_server"),
        "objstor" => Some("cmdb_ci_cloud_object_storage"),
        "vm" => Some("cmdb_ci_virtualization_server"),
        "ctr" if p == "docker" => Some("cmdb_ci_docker_engine"),
        "ctr" => None,
        "net" | "fabric" => Some("cmdb_ci_netgear"),
        "fc" | "stor-net" => Some("cmdb_ci_storage_switch"),
        "cloud" => Some("cmdb_ci_cloud_service_account"),
        "orc" if p == "nomad" => Some("cmdb_ci_appl"),
        "orc" => Some("cmdb_ci_kubernetes_cluster"),
        "test" => None,
        _ => Some("cmdb_ci_appl"),
    }
}

/// The crosswalk of one ontos.
pub fn crosswalk_of(o: &OntosType) -> Crosswalk {
    Crosswalk { otel: otel(o), cim_class: cim(o), csdm_class: csdm(o) }
}

/// The crosswalk of a registered ontos by its id.
pub fn crosswalk(id: &str) -> Option<Crosswalk> {
    crate::get(id).map(crosswalk_of)
}

/// The registered ontos a telemetry signal names: `("db.system.name",
/// "postgresql")` → every PostgreSQL-speaking ontos.
pub fn by_otel(attribute: &str, value: &str) -> Vec<&'static OntosType> {
    let mut v: Vec<&'static OntosType> =
        crate::all().filter(|o| otel(o).is_some_and(|n| n.attribute == attribute && n.value == value)).collect();
    v.sort_by_key(|o| o.id);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use ifas_entity::{AssetKind, DataKind};

    fn o(id: &'static str, category: &'static str) -> OntosType {
        OntosType {
            id,
            category,
            vendor: "x",
            object_kinds: &[AssetKind::Data(DataKind::Database)],
            capabilities: &[],
            actions: &[],
            links: &[],
        }
    }

    #[test]
    fn product_segment_and_stems() {
        assert_eq!(product(&o("ontos-db-pg-aurora", "db")), "pg-aurora");
        assert_eq!(product(&o("ontos-stor-brocade-san", "stor-net")), "brocade-san");
        assert_eq!(product(&o("ontos-virt-vsphere", "vm")), "vsphere");
        assert!(is("pg-aurora", "pg") && is("pg", "pg") && !is("pgx", "pg"));
        assert!(is("ora-exa-rac", "ora") && !is("oracle-bpm", "ora"));
    }

    #[test]
    fn databases_map_to_the_otel_names() {
        for (id, want) in [
            ("ontos-db-pg", "postgresql"),
            ("ontos-db-pg-patroni", "postgresql"),
            ("ontos-db-edb-epas", "postgresql"),
            ("ontos-db-mysql-rds", "mysql"),
            ("ontos-db-mariadb-galera", "mariadb"),
            ("ontos-db-mssql-ag", "microsoft.sql_server"),
            ("ontos-db-ora-exa-rac", "oracle.db"),
            ("ontos-db-db2-purescale", "ibm.db2"),
            ("ontos-db-db2-zos", "ibm.db2"),
            ("ontos-db-mongodb-atlas", "mongodb"),
            ("ontos-db-sap-hana", "sap.hana"),
            ("ontos-db-maxdb", "sap.maxdb"),
            ("ontos-db-ase", "other_sql"),
        ] {
            let c = crosswalk_of(&o(id, "db"));
            assert_eq!(c.otel, Some(OtelName { attribute: "db.system.name", value: want }), "{id}");
            assert_eq!(c.cim_class, Some("CIM_DatabaseSystem"));
            assert!(c.csdm_class.unwrap().starts_with("cmdb_ci_db_"));
        }
        assert_eq!(crosswalk_of(&o("ontos-db-pg-rds", "db")).csdm_class, Some("cmdb_ci_db_postgresql_instance"));
        assert_eq!(crosswalk_of(&o("ontos-db-cassandra", "db")).csdm_class, Some("cmdb_ci_db_instance"));
    }

    #[test]
    fn other_categories() {
        let k = crosswalk_of(&o("ontos-msg-kafka", "msg"));
        assert_eq!(k.otel, Some(OtelName { attribute: "messaging.system", value: "kafka" }));
        assert_eq!(crosswalk_of(&o("ontos-msg-nats", "msg")).otel, None);
        assert_eq!(crosswalk_of(&o("ontos-cache-keydb", "cache")).otel.unwrap().value, "redis");
        assert_eq!(crosswalk_of(&o("ontos-cache-aws-elasticache", "cache")).otel, None);
        assert_eq!(crosswalk_of(&o("ontos-cloud-oci", "cloud")).otel.unwrap().value, "oracle_cloud");
        let s = crosswalk_of(&o("ontos-stor-netapp-ontap", "stor"));
        assert_eq!((s.otel, s.cim_class, s.csdm_class), (None, Some("CIM_ComputerSystem"), Some("cmdb_ci_storage_server")));
        assert_eq!(crosswalk_of(&o("ontos-fabric-ufm", "fabric")).cim_class, Some("CIM_AdminDomain"));
        assert_eq!(crosswalk_of(&o("ontos-orc-openshift", "orc")).csdm_class, Some("cmdb_ci_kubernetes_cluster"));
        assert_eq!(crosswalk_of(&o("ontos-ctr-podman", "ctr")), Crosswalk { otel: None, cim_class: None, csdm_class: None });
        assert_eq!(crosswalk_of(&o("ontos-wf-airflow", "wf")).cim_class, Some("CIM_ApplicationSystem"));
    }

    #[test]
    fn registered_ontos_are_found_by_id_and_by_signal() {
        // the crate's own fixture (category `test`) is registered and has no standard name
        assert_eq!(crosswalk("ontos-test-fixture"), Some(Crosswalk { otel: None, cim_class: None, csdm_class: None }));
        assert_eq!(crosswalk("ontos-unknown"), None);
        assert!(by_otel("db.system.name", "postgresql").iter().all(|o| o.category == "db"));
    }
}
