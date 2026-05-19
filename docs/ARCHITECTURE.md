# SignalForge Architecture

## System Model

```mermaid
flowchart LR
  UI["React Investigation Workbench"] --> Tauri["Tauri v2 Command Boundary"]
  Tauri --> Rust["Rust Services"]
  Rust --> SQLite["SQLite Case Store + FTS"]
  Rust --> Transform["Transform Runtime"]
  Transform --> Sandbox["Sandboxed Tool/API Adapters"]
  Rust --> Events["Tauri Event Stream"]
  Events --> UI
  UI --> Graph["Cytoscape Graph Engine"]
  UI --> Map["MapLibre View"]
  UI --> AI["Ollama-Ready AI Panel"]
```

## Core Decisions

- Local-first: all case data is stored in SQLite by default.
- Graph-centric: entities and relationships are first-class records, not derived dashboard rows.
- Transform boundary: every enrichment is an adapter with input types, risk class, source attribution, logs, and cancellable execution.
- Privacy-first: optional services such as Qdrant and Ollama are local dependencies, not cloud requirements.
- Future-ready: the schema separates cases, evidence, notes, transforms, summaries, and graph state so collaboration, sync, STIX/TAXII, and plugin marketplaces can be added without replacing the core model.

## Data Model

```mermaid
erDiagram
  cases ||--o{ entities : contains
  cases ||--o{ relationships : contains
  cases ||--o{ evidence : stores
  cases ||--o{ notes : records
  cases ||--o{ transform_runs : audits
  entities ||--o{ relationships : source
  entities ||--o{ relationships : target
  entities ||--o{ evidence : supports
```

## Transform Runtime

Phase 2 introduces a Rust transform trait and registry. Transforms are async, stream progress through Tauri events, can emit entities, relationships, evidence artifacts, timeline events, and feed events, and are applied through the SQLite store with provenance.

- `local.dns.resolve`
- `local.username.pivot`
- `local.email.breach-hints`
- `local.infra.cert`
- `local.whois.lookup`
- `local.reverse-dns`
- `local.asn.lookup`
- `local.ip.geo`
- `local.archive.wayback`
- `api.intel.boundary`

Production adapters should be added behind the same interface and isolated by permission:

- local binary execution with allowlisted command paths and argument builders
- API adapters with keychain-backed secret lookup
- Dockerized adapters for heavier tools
- per-run source attribution and cache records

```mermaid
flowchart LR
  Entity["Input Entity"] --> Registry["Transform Registry"]
  Registry --> Runtime["Async Runtime"]
  Runtime --> Progress["Progress Events"]
  Runtime --> Output["Transform Output"]
  Output --> Store["SQLite Store"]
  Store --> Graph["Graph Delta"]
  Store --> Feed["Intelligence Feed"]
  Store --> Timeline["Timeline Events"]
  Store --> Evidence["Evidence Locker"]
```

## Evidence Pipeline

Evidence ingestion accepts browser-provided file bytes, hashes the content locally, extracts text for text/CSV/JSON/HTML files, records parser boundaries for PDF/OCR/archive workflows, detects common observables, creates review-required suggested entities, writes timeline/feed events, and stores a local deterministic embedding for semantic search. No cloud service is called by default.

## AI / Retrieval Plan

The AI layer should use:

- Ollama for local chat and embeddings.
- SQLite FTS for lexical retrieval.
- sqlite-vec for embedded local-first vector search or Qdrant as an optional service.
- Evidence/entity chunking with source attribution.
- Prompt templates that produce hypotheses, pivots, summaries, and report sections without acting as a mascot.

The current implementation provides a structured local `AiInsight` output with confidence, citations, hypotheses, and next steps. It is intentionally conservative: it does not create claims or mutate notes.

## Plugin Boundary

Plugins are represented by manifest records with capability, version, risk, permissions, and entry metadata. Built-ins seed manifests for Sherlock, Tesseract, and Ollama. Runtime sandboxing is expressed in the manifest now and should be enforced before live subprocess/network adapters are enabled.
