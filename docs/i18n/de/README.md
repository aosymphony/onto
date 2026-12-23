---
translated_from: {source: ../README.md, sha256: 131bee8ce6ae2c720f6e6c23d9900da04ff0feb308be49071c228456b389e6c1, lang: de}
---

# onto — Config/Auth/Error-Vokabular je externem Produkt

**Liefert das typisierte Vokabular `Config` / `Auth` / `Error` für jedes
externe Produkt, das die AO-Plattform anbindet.** Eine kleine
`product-fndn`-Crate je Hersteller/Produkt (~304 Crates unter
`ontos/<cat>/<id>/`) stellt eine serde-`Config` bereit, die beschreibt, wie
dieses Produkt angesprochen wird, einen `Auth`-Typ (meist der kanonische
Alias `asset::HttpServiceAuth`) und einen produktspezifischen `Error`. Diese
Crates sind **nur Vokabular** — die Discoverer, Extraktoren und
Emitter, die sie nutzen, liegen in `ao-disc` / `ao-extr` / `ao-emit` /
`ao-mftr` / `ao-prot`. Aus `ao-base` herausgelöst (es machte ~86 % dieses Repos aus, ein
anderes Anliegen als herstellerunabhängige kanonische Typen), damit die
fndn-Grundebene schlank bleibt.

> **Substrat · eingebettet** · Oberflächen: **Bibliothek**

## Oberflächen

- **Bibliothek** — hängen Sie von den Crates `ontos-<cat>-<id>` ab (zum Beispiel
  `ontos-db-ora`, `ontos-wf-cicd-gitlab`). Jede liefert `Config`
  + `Auth` + `Error` für ein externes Produkt und sonst nichts; ein
  Emitter/Extraktor zieht genau die Produkte herein, mit denen er spricht. Kein CLI,
  keine GUI, keine Binaries — dieses Repo liefert Typen, keine Kommandos.

## Aufbau

```
ao-onto/
├── ontos/<cat>/<id>/   one product-fndn crate per external product,
│                         e.g. ontos/db/oracle, ontos/wf/cicd/gitlab —
│                         each exposes Config + Auth (asset::HttpServiceAuth)
│                         + Error for that product
├── scripts/              deploy.sh generate — man pages, cli.yaml, API docs
├── Makefile              build / test / doc / fmt / clippy
└── Cargo.toml            workspace
```

Der Aufbau folgt [`../ao/LAYOUT-conventions.md`](../ao/LAYOUT-conventions.md)
(eine Bibliothek: kein `cli/`, kein `deploy/`, keine Man-Pages).

Die ~304 Crates sind unter `ontos/` in Produktkategorien gruppiert:

| Kat. | Was | Kat. | Was |
|---|---|---|---|
| `fs` | Dateisysteme / NAS-Clients und -Server | `db` | Datenbanken |
| `wf` | Workflow / CI-CD / Scheduler | `stor` | Speicher-Arrays |
| `prot` | Cyber-Protect- / Backup-Produkte | `objstor` | Objektspeicher |
| `msg` | Messaging / Streaming | `bpms` | BPM-Suiten |
| `rpa` | RPA-Plattformen | `orc` | Orchestratoren |
| `mftr` | Managed File Transfer | `cache` | Caches |
| `wl` | Workload-Manager / Scheduler | `net` | Netzwerkgeräte |
| `idp` | Identity-Provider | `cloud` | Cloud-Konten |
| `fabric` | Interconnect-Fabrics | `vm` | Hypervisoren |
| `saas` | SaaS-Apps | `ipaas` | Integration-PaaS |
| `obsv` | Observability | `iac` | Infrastructure as Code |
| `cm` | Konfigurationsmanagement | `stor-net` | Speichernetze |

Jede Crate ist ein Blatt: Sie hängt nur von `fndn-asset-entity` (aus `ao-fndn`)
plus `serde` / `thiserror` ab.

## Abhängigkeiten / Abhängige

Dieses Repo (ein Bibliotheks-Repo — kein Familien-CLI) steht in den zwei
Abhängigkeitsgraphen der Flotte nur über den Rust-Graphen. Kantenkonvention: Eine Kante
zeigt von der Abhängigkeit → zum Abhängigen, Abhängigkeiten sind also eingehende Nachbarn und
Abhängige ausgehende Nachbarn.

**Der Rust-Graph** — Repos (Familien), die die Crates der anderen per
Git-Tag importieren:

- **rust-dependencies:** `ao-asfm` — die Crate `fndn-asset-entity`, für die
  gemeinsamen Primitive `HttpServiceAuth` / `RunnerKind`, die die Typen je Produkt
  wiederverwenden — und `ao-wfen` (`wfen-lib-planner`, genutzt von der
  Generator-Crate). Sonst nichts über Repo-Grenzen.
- **rust-dependents:** nachgelagerte Repos (Familien), die
  gegen externe Systeme finden/extrahieren/ausgeben — `ao-disc`,
  `ao-emit`, `ao-extr` —, jedes
  mit den wenigen `ontos-*`-Crates für die Produkte, die es
  anbindet.

Nicht Teil des Workflow-Graphen — ein Bibliotheks-Repo ist nur über den
Rust-Graphen eingebunden.

## Bauen / testen

```sh
cargo build --workspace
cargo test  --workspace
```

## Einbindung ins Polyrepo

WIE der Rust-Graph oben technisch verdrahtet ist: Jede Kante über Repo-Grenzen
ist per Git-Tag gegen `github.com/bs2910/ao-*` festgelegt, sodass ein frischer
eigenständiger Klon baut, indem er
seine Geschwister von GitHub holt. Für die lokale gemeinsame Entwicklung lenkt ein von Git ignorierter
Override `[patch]` in `.cargo/config.toml` (erzeugt von
`ao/scripts/build/cohort-convert-to-patch.py`) diese Abhängigkeiten auf die daneben liegenden
Arbeits-Checkouts um. Jedes Repo bauen/testen Sie mit `ao/fleet/build-all.sh`.

Jede Crate erbt `version` / `edition` / `rust-version` / `license` /
`authors` aus `[workspace.package]` in der `Cargo.toml` der Wurzel; Paketnamen
werden aus dem Pfad abgeleitet (Pfad relativ zu `systems` mit `/`→`-`).

## Diagramme

- Jedes Bild unten erzeugt `aoex diag` aus einer Quelle, die AO hält — nie von Hand gezeichnet; `aoex diag export --docs` auf dieser Seite zeichnet sie neu, und die Gate-Prüfung check-doc-diagrams der Flotte schlägt bei einem veralteten Bild fehl.
- Die Begriffe: Ein DAG (gerichteter azyklischer Graph) hat Pfeile in eine Richtung und keinen Pfad, der zurückführt — eine Karte, eine Build-Reihenfolge, eine Kette; ein DG (gerichteter Graph) darf einen haben — die Abhängigkeiten der Familien, ein Netzwerk, ein Zustandsautomat.

- Als UML-Komponente: was sie nutzt, wer sie nutzt, die Daemons, die sie mitbringt.

<!-- diag:view uml_component_onto -->
![UML: onto — Komponenten](docs/diagrams/types/uml_component_onto.svg)

- Die Produkte, mit denen AO spricht, als OWL-Klassenhierarchie (Ontologie).

<!-- diag:view ontology_onto_taxonomy -->
![Ontologie: die Produkte, mit denen AO spricht — Klassen](docs/diagrams/types/ontology_onto_taxonomy.svg)
