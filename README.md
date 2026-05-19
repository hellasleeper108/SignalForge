# SignalForge

SignalForge is a local-first OSINT investigation workstation for graph-centric research, cyber analysis, journalism, and threat hunting.

The MVP includes a Tauri v2 desktop shell, React/TypeScript frontend, Rust command backend, SQLite persistence, sample case data, Cytoscape graph visualization, MapLibre geospatial view, timeline/evidence/notebook views, local transform scaffolding, search, and an Ollama-ready AI investigator panel.

![SignalForge investigation graph](docs/assets/signalforge-workstation.jpg)

## Current MVP Surface

- Case management with seeded local investigation data.
- Universal entity and relationship model for common OSINT pivots.
- Interactive Cytoscape graph with force layout, search dimming, node selection, right-click transform execution, edge labels, and minimap.
- Evidence locker with hash and extracted text fields.
- Timeline and MapLibre views synchronized to case data.
- Event-driven transform progress emitted from Rust to the UI.
- SQLite schema with normalized cases, entities, relationships, evidence, notes, transform runs, and AI summaries.
- Transform adapter boundary for SpiderFoot, theHarvester, Sherlock, Holehe, Amass, Shodan, Censys, Whois, DNS, reverse DNS, SSL, and Wayback integrations.
- Browser-preview fallback data so the frontend can be inspected before launching Tauri.

## Phase 2 Intelligence Engine

- Async Rust transform registry with structured metadata, progress events, evidence output, timeline output, and feed output.
- Initial transform set for username, email, DNS, reverse DNS, Whois, SSL, ASN, GeoIP, Wayback, and Shodan/Censys credential-boundary enrichment.
- Drag/drop evidence ingestion for local file bytes with SHA-256 hashing, text extraction, parser boundaries for OCR/PDF/archive, observable extraction, review-required suggested entities, timeline events, and local embeddings.
- Persistent intelligence feed for transform activity, discoveries, evidence ingestion, graph changes, and alerts.
- Structured AI investigator output with confidence, citations, hypotheses, and next steps.
- Advanced search across entities, evidence, feed, timeline, metadata, and local deterministic semantic matches.
- Plugin manifest system for transforms, evidence parsers, exporters, and AI providers.
- Case export boundary for Markdown and JSON reports.

## Repository Layout

```text
SignalForge/
  apps/desktop/              React + Tauri desktop app
    src/                     Frontend feature modules
    src-tauri/               Rust backend, SQLite store, Tauri commands
  packages/shared/           Shared TypeScript types
  packages/transform-sdk/    Transform adapter contracts
  docs/                      Architecture, API, install guide
  docker/                    Optional local services
```

## Quick Start

```bash
npm install
npm run dev
```

For the desktop runtime:

```bash
npm run tauri dev -w @signalforge/desktop
```

The SQLite database is created under the platform app-data directory as `signalforge.sqlite3`.

## Security Posture

SignalForge defaults to local storage and local transforms. Network and API-backed transforms should run through explicit adapters with source attribution, cancellation, audit logs, and secret lookup through the platform keychain or encrypted local vault. No secrets are hardcoded.
