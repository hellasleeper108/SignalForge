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

## AI

- `ai_summarize(case_id: string) -> string`

The MVP implementation returns a local deterministic analytic summary. The intended production adapter is Ollama chat over retrieved case context.
