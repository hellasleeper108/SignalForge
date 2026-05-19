import { invoke } from "@tauri-apps/api/core";
import type {
  AdvancedSearchQuery,
  AdvancedSearchResults,
  AiInsight,
  Entity,
  EvidenceIngestRequest,
  EvidenceIngestResult,
  ExportRequest,
  ExportResult,
  FeedEvent,
  GraphPayload,
  InvestigationCase,
  PluginManifest,
  Relationship,
  SearchResults,
  TimelineEvent,
  TransformDefinition
} from "@signalforge/shared";
import { sampleCase, sampleFeed, sampleGraph, samplePlugins, sampleTimeline, sampleTransforms } from "./sample";

const tauriAvailable = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(command: string, args?: Record<string, unknown>, fallback?: T): Promise<T> {
  if (!tauriAvailable) {
    if (fallback !== undefined) return fallback;
    throw new Error(`Tauri command ${command} unavailable in browser preview`);
  }
  return invoke<T>(command, args);
}

export const api = {
  listCases: () => call<InvestigationCase[]>("list_cases", undefined, [sampleCase]),
  createCase: (title: string) => call<InvestigationCase>("create_case", { title }),
  getCaseGraph: (caseId: string) => call<GraphPayload>("get_case_graph", { caseId }, sampleGraph),
  listFeedEvents: (caseId: string) => call<FeedEvent[]>("list_feed_events", { caseId }, sampleFeed),
  listTimelineEvents: (caseId: string) => call<TimelineEvent[]>("list_timeline_events", { caseId }, sampleTimeline),
  listPlugins: () => call<PluginManifest[]>("list_plugins", undefined, samplePlugins),
  listTransforms: () => call<TransformDefinition[]>("list_transforms", undefined, sampleTransforms),
  runTransform: (caseId: string, entityId: string, transformId: string) =>
    call<string>("run_transform", { caseId, entityId, transformId }, "browser-preview-run"),
  globalSearch: (caseId: string, query: string) =>
    call<SearchResults>("global_search", { caseId, query }, {
      entities: sampleGraph.entities.filter((e) => `${e.label} ${e.value} ${e.tags.join(" ")}`.toLowerCase().includes(query.toLowerCase())),
      evidence: sampleGraph.evidence.filter((e) => `${e.title} ${e.extracted_text}`.toLowerCase().includes(query.toLowerCase()))
    }),
  advancedSearch: (input: AdvancedSearchQuery) =>
    call<AdvancedSearchResults>("advanced_search", { input }, {
      entities: sampleGraph.entities.filter((e) => `${e.label} ${e.value}`.toLowerCase().includes(input.query.toLowerCase())),
      evidence: sampleGraph.evidence,
      feed_events: sampleFeed,
      timeline_events: sampleTimeline,
      semantic_matches: []
    }),
  ingestEvidence: (input: EvidenceIngestRequest) =>
    call<EvidenceIngestResult>("ingest_evidence", { input }, {
      evidence: sampleGraph.evidence[0],
      suggested_entities: [],
      feed_events: sampleFeed
    }),
  aiSummarize: (caseId: string) =>
    call<AiInsight>("ai_summarize", { caseId }, {
      summary: "Local analytic summary: this case clusters around alias reuse, infrastructure overlap, and a certificate timeline pivot.",
      confidence: 0.68,
      citations: sampleGraph.entities.slice(0, 3).map((entity) => entity.id),
      hypotheses: ["Alias reuse may connect account and infrastructure pivots."],
      next_steps: ["Run DNS and archive transforms on domain nodes."]
    }),
  exportCase: (input: ExportRequest) =>
    call<ExportResult>("export_case", { input }, {
      filename: "signalforge-report.md",
      mime_type: "text/markdown",
      content: "# SignalForge Report\n\nBrowser preview export."
    }),
  addEntity: (input: Omit<Entity, "id" | "created_at" | "updated_at">) => call<Entity>("add_entity", { input }),
  addRelationship: (input: Omit<Relationship, "id" | "created_at">) => call<Relationship>("add_relationship", { input })
};
