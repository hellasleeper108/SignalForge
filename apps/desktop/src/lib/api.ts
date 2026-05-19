import { invoke } from "@tauri-apps/api/core";
import type { Entity, GraphPayload, InvestigationCase, Relationship, SearchResults, TransformDefinition } from "@signalforge/shared";
import { sampleCase, sampleGraph, sampleTransforms } from "./sample";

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
  listTransforms: () => call<TransformDefinition[]>("list_transforms", undefined, sampleTransforms),
  runTransform: (caseId: string, entityId: string, transformId: string) =>
    call<string>("run_transform", { caseId, entityId, transformId }, "browser-preview-run"),
  globalSearch: (caseId: string, query: string) =>
    call<SearchResults>("global_search", { caseId, query }, {
      entities: sampleGraph.entities.filter((e) => `${e.label} ${e.value} ${e.tags.join(" ")}`.toLowerCase().includes(query.toLowerCase())),
      evidence: sampleGraph.evidence.filter((e) => `${e.title} ${e.extracted_text}`.toLowerCase().includes(query.toLowerCase()))
    }),
  aiSummarize: (caseId: string) =>
    call<string>("ai_summarize", { caseId }, "Local analytic summary: this case clusters around alias reuse, infrastructure overlap, and a certificate timeline pivot."),
  addEntity: (input: Omit<Entity, "id" | "created_at" | "updated_at">) => call<Entity>("add_entity", { input }),
  addRelationship: (input: Omit<Relationship, "id" | "created_at">) => call<Relationship>("add_relationship", { input })
};
