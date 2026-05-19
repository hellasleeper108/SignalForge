import type { Entity, EntityType, Evidence, FeedEvent, Relationship, TimelineEvent, TransformProgress } from "@signalforge/shared";

export interface TransformContext {
  caseId: string;
  apiKeys: Record<string, string | undefined>;
  signal: AbortSignal;
  log(message: string): void;
  progress(update: Pick<TransformProgress, "progress" | "message" | "severity">): void;
  cache<T>(key: string, producer: () => Promise<T>, ttlMs?: number): Promise<T>;
  rateLimit(bucket: string, permitsPerMinute: number): Promise<void>;
}

export interface TransformResult {
  entities: Array<Omit<Entity, "id" | "case_id" | "created_at" | "updated_at">>;
  relationships: Array<Omit<Relationship, "id" | "case_id" | "created_at"> & { source_ref?: string; target_ref?: string }>;
  evidence: Array<Omit<Evidence, "id" | "case_id" | "created_at">>;
  timelineEvents: Array<Omit<TimelineEvent, "id" | "case_id">>;
  feedEvents: Array<Omit<FeedEvent, "id" | "case_id" | "timestamp">>;
}

export interface TransformAdapter {
  id: string;
  name: string;
  description: string;
  inputTypes: EntityType[];
  risk: "local" | "network" | "external-api";
  timeoutMs: number;
  retries: number;
  capabilities: string[];
  run(input: Entity[], context: TransformContext): Promise<TransformResult>;
}

export interface PluginManifest {
  id: string;
  name: string;
  version: string;
  description: string;
  capability: "transform" | "evidence-parser" | "exporter" | "ai-provider";
  risk: "local" | "subprocess" | "network" | "external-api" | "local-service";
  permissions: string[];
  entry: string;
}
