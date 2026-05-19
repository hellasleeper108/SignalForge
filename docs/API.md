# API Docs

Tauri commands exposed by the Rust backend:

## Cases

- `list_cases() -> InvestigationCase[]`
- `create_case(title: string) -> InvestigationCase`
- `get_case_graph(case_id: string) -> GraphPayload`

## Entities and Relationships

- `add_entity(input: NewEntity) -> Entity`
- `add_relationship(input: NewRelationship) -> Relationship`

## Transforms

- `list_transforms() -> TransformDefinition[]`
- `run_transform(case_id: string, entity_id: string, transform_id: string) -> string`
- `list_plugins() -> PluginManifest[]`

Events:

- `transform-progress`

Payload:

```ts
interface TransformProgress {
  run_id: string;
  transform_id: string;
  entity_id: string;
  status: "queued" | "running" | "completed" | "failed" | "cancelled";
  progress: number;
  message: string;
}
```

## Search

- `global_search(case_id: string, query: string) -> SearchResults`
- `advanced_search(input: AdvancedSearchQuery) -> AdvancedSearchResults`

Advanced search covers entities, evidence, feed events, timeline events, and local deterministic semantic matches.

## Evidence

- `ingest_evidence(input: EvidenceIngestRequest) -> EvidenceIngestResult`

The ingestion input carries a filename, MIME type, base64 content, and source label. The backend hashes bytes, extracts safe local text, detects observables, stores evidence, creates review-required suggested entities, and emits feed/timeline records.

## AI

- `ai_summarize(case_id: string) -> AiInsight`

The implementation returns a local deterministic analytic insight with confidence, citations, hypotheses, and next steps. The intended production adapter is Ollama chat over retrieved case context.

## Timeline And Feed

- `list_feed_events(case_id: string) -> FeedEvent[]`
- `list_timeline_events(case_id: string) -> TimelineEvent[]`

## Export

- `export_case(input: ExportRequest) -> ExportResult`

Supported formats now include `markdown` and `json`. PDF and graph-snapshot exports should be layered on top of this exporter boundary.
