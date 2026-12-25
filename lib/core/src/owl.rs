//! The vocabulary as an ontology: OWL 2 in Turtle, built from the
//! link-time registry — every ontos that is linked into the caller,
//! `lib/systems` and `lib/products` alike.
//!
//! * a class per category (`onto:category_db`) under `onto:Ontos`, a class
//!   per ontos (`onto:ontos-db-pg`) under its category;
//! * capabilities, actions, relation kinds and asset kinds are individuals
//!   (`onto:cap_Discoverable`, `onto:act_Discover`, `onto:rel_HostedOn`,
//!   `onto:kind_Data_Database`); an ontos class carries them as
//!   `owl:hasValue` restrictions on the properties `onto:hasCapability`,
//!   `onto:supportsAction`, `onto:linksBy`, `onto:manifestsAs` — a reasoner
//!   answers "which products can be protected" from the file alone;
//! * an action names the capability that gates it (`onto:requiresCapability`);
//! * the vendor segment, the stability level, the supported versions, the
//!   identity keys ([`crate::meta`]) and the crosswalk to OpenTelemetry,
//!   CIM and CSDM ([`crate::crosswalk`]) are annotations.
//!
//! The text is deterministic (sorted by id): a published file can be
//! checked against the code.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::OntosType;

/// The namespace of the vocabulary.
pub const NAMESPACE: &str = "https://aomation.net/ontology/onto#";

/// A Turtle local name from a Rust `Debug` form (`Data(Database)` →
/// `Data_Database`).
fn local(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut gap = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '-' {
            if gap && !out.is_empty() {
                out.push('_');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    out
}

fn lit(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn versions_text(m: &crate::meta::OntosMeta) -> Vec<String> {
    m.versions
        .iter()
        .map(|r| match r.to {
            Some(to) => format!("{}..{}", r.from, to),
            None => format!("{}..", r.from),
        })
        .collect()
}

/// The ontology of the ontos given (sorted by id).
pub fn turtle_of<'a>(ontos: impl IntoIterator<Item = &'a OntosType>) -> String {
    let mut all: Vec<&OntosType> = ontos.into_iter().collect();
    all.sort_by_key(|o| o.id);
    all.dedup_by_key(|o| o.id);

    let mut cats = BTreeSet::new();
    let mut caps = BTreeSet::new();
    let mut acts = BTreeSet::new();
    let mut rels = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for o in &all {
        cats.insert(o.category);
        for c in o.capabilities {
            caps.insert(format!("{c:?}"));
        }
        for a in o.actions {
            acts.insert((format!("{a:?}"), format!("{:?}", a.required_capability())));
            caps.insert(format!("{:?}", a.required_capability()));
        }
        for l in o.links {
            rels.insert(format!("{l:?}"));
        }
        for k in o.object_kinds {
            kinds.insert(format!("{k:?}"));
        }
    }

    let mut t = String::new();
    let _ = writeln!(t, "@prefix onto: <{NAMESPACE}> .");
    t.push_str("@prefix owl: <http://www.w3.org/2002/07/owl#> .\n");
    t.push_str("@prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .\n");
    t.push_str("@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n");
    let _ = writeln!(t, "<{}> a owl:Ontology ;", NAMESPACE.trim_end_matches('#'));
    t.push_str("    rdfs:label \"AO onto — the vocabulary of external products\" ;\n");
    let _ = writeln!(t, "    rdfs:comment \"{} ontos in {} categories.\" .\n", all.len(), cats.len());

    for (class, label) in [
        ("Ontos", "an external product or system kind"),
        ("Capability", "what an ontos supports"),
        ("Action", "an executor action applicable to an ontos"),
        ("RelationKind", "a kind of relationship an ontos takes part in"),
        ("AssetKind", "a canonical asset kind an ontos manifests as"),
    ] {
        let _ = writeln!(t, "onto:{class} a owl:Class ; rdfs:label {} .", lit(label));
    }
    t.push('\n');
    for (prop, range) in [
        ("hasCapability", "Capability"),
        ("supportsAction", "Action"),
        ("linksBy", "RelationKind"),
        ("manifestsAs", "AssetKind"),
    ] {
        let _ = writeln!(t, "onto:{prop} a owl:ObjectProperty ; rdfs:domain onto:Ontos ; rdfs:range onto:{range} .");
    }
    t.push_str("onto:requiresCapability a owl:ObjectProperty ; rdfs:domain onto:Action ; rdfs:range onto:Capability .\n");
    for ann in ["vendor", "stability", "supportedVersions", "identityKey", "otelAttribute", "cimClass", "csdmClass"] {
        let _ = writeln!(t, "onto:{ann} a owl:AnnotationProperty .");
    }
    t.push('\n');

    for c in &caps {
        let _ = writeln!(t, "onto:cap_{} a owl:NamedIndividual , onto:Capability ; rdfs:label {} .", local(c), lit(c));
    }
    for (a, gate) in &acts {
        let _ = writeln!(
            t,
            "onto:act_{} a owl:NamedIndividual , onto:Action ; rdfs:label {} ; onto:requiresCapability onto:cap_{} .",
            local(a),
            lit(a),
            local(gate)
        );
    }
    for r in &rels {
        let _ = writeln!(t, "onto:rel_{} a owl:NamedIndividual , onto:RelationKind ; rdfs:label {} .", local(r), lit(r));
    }
    for k in &kinds {
        let _ = writeln!(t, "onto:kind_{} a owl:NamedIndividual , onto:AssetKind ; rdfs:label {} .", local(k), lit(k));
    }
    t.push('\n');
    for c in &cats {
        let _ = writeln!(t, "onto:category_{} a owl:Class ; rdfs:subClassOf onto:Ontos ; rdfs:label {} .", local(c), lit(c));
    }
    t.push('\n');

    for o in &all {
        let _ = writeln!(t, "onto:{} a owl:Class ;", local(o.id));
        let _ = writeln!(t, "    rdfs:subClassOf onto:category_{} ;", local(o.category));
        let mut restrict = |prop: &str, prefix: &str, values: Vec<String>| {
            let set: BTreeSet<String> = values.into_iter().collect();
            for v in set {
                let _ = writeln!(
                    t,
                    "    rdfs:subClassOf [ a owl:Restriction ; owl:onProperty onto:{prop} ; owl:hasValue onto:{prefix}_{} ] ;",
                    local(&v)
                );
            }
        };
        restrict("hasCapability", "cap", o.capabilities.iter().map(|c| format!("{c:?}")).collect());
        restrict("supportsAction", "act", o.actions.iter().map(|a| format!("{a:?}")).collect());
        restrict("linksBy", "rel", o.links.iter().map(|l| format!("{l:?}")).collect());
        restrict("manifestsAs", "kind", o.object_kinds.iter().map(|k| format!("{k:?}")).collect());
        let _ = writeln!(t, "    onto:vendor {} ;", lit(o.vendor));
        let _ = writeln!(t, "    onto:stability {} ;", lit(crate::meta::stability(o.id).as_str()));
        if let Some(m) = crate::meta::meta(o.id) {
            for v in versions_text(m) {
                let _ = writeln!(t, "    onto:supportedVersions {} ;", lit(&v));
            }
        }
        for k in crate::meta::identity_keys(o.id).unwrap_or(crate::meta::default_identity(o.category)) {
            let _ = writeln!(t, "    onto:identityKey {} ;", lit(k));
        }
        let x = crate::crosswalk::crosswalk_of(o);
        if let Some(n) = x.otel {
            let _ = writeln!(t, "    onto:otelAttribute {} ;", lit(&format!("{}={}", n.attribute, n.value)));
        }
        if let Some(c) = x.cim_class {
            let _ = writeln!(t, "    onto:cimClass {} ;", lit(c));
        }
        if let Some(c) = x.csdm_class {
            let _ = writeln!(t, "    onto:csdmClass {} ;", lit(c));
        }
        let _ = writeln!(t, "    rdfs:label {} .\n", lit(o.id));
    }
    t
}

/// The ontology of every ontos linked into this program.
pub fn to_turtle() -> String {
    turtle_of(crate::all())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_names() {
        assert_eq!(local("Data(Database)"), "Data_Database");
        assert_eq!(local("ontos-db-pg"), "ontos-db-pg");
        assert_eq!(local("Other { category: \"x\", kind: \"y\" }"), "Other_category_x_kind_y");
    }

    #[test]
    fn the_fixture_is_a_class_with_its_capabilities_as_restrictions() {
        let t = to_turtle();
        assert!(t.contains("onto:ontos-test-fixture a owl:Class ;"), "{t}");
        assert!(t.contains("rdfs:subClassOf onto:category_test ;"));
        assert!(t.contains("owl:onProperty onto:hasCapability ; owl:hasValue onto:cap_Protectable ]"));
        assert!(t.contains("owl:onProperty onto:supportsAction ; owl:hasValue onto:act_Discover ]"));
        assert!(t.contains("owl:onProperty onto:linksBy ; owl:hasValue onto:rel_HostedOn ]"));
        assert!(t.contains("owl:onProperty onto:manifestsAs ; owl:hasValue onto:kind_Data_Database ]"));
        assert!(t.contains("onto:act_Discover a owl:NamedIndividual , onto:Action ; rdfs:label \"Discover\" ; onto:requiresCapability onto:cap_Discoverable ."));
        assert!(t.contains("onto:stability \"stable\" ;"));
        assert!(t.contains("onto:supportedVersions \"13..17\" ;"));
        assert!(t.contains("onto:identityKey \"system_identifier\" ;"));
    }

    #[test]
    fn the_text_is_deterministic_and_every_name_it_uses_is_declared() {
        let t = to_turtle();
        assert_eq!(t, to_turtle());
        // every onto:cap_/act_/rel_/kind_/category_ used in a class is declared as a subject
        for line in t.lines() {
            for part in line.split_whitespace() {
                let name = part.trim_end_matches([';', '.', ',', ']']);
                if ["onto:cap_", "onto:act_", "onto:rel_", "onto:kind_", "onto:category_"].iter().any(|p| name.starts_with(p)) {
                    assert!(t.contains(&format!("\n{name} a ")), "{name} is used but not declared");
                }
            }
        }
        // statements end properly: no class block is left open
        assert!(t.trim_end().ends_with('.'));
        // one class block per ontos
        assert_eq!(t.lines().filter(|l| l.ends_with(" a owl:Class ;")).count(), crate::all().count());
    }
}
