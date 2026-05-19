import type { Entity, EntityType, Relationship } from "@signalforge/shared";

export interface TransformContext {
  caseId: string;
  apiKeys: Record<string, string | undefined>;
  signal: AbortSignal;
  log(message: string): void;
}

export interface TransformResult {
  entities: Array<Omit<Entity, "id" | "case_id" | "created_at" | "updated_at">>;
  relationships: Array<Omit<Relationship, "id" | "case_id" | "created_at"> & { source_ref?: string; target_ref?: string }>;
}

export interface TransformAdapter {
  id: string;
  name: string;
  description: string;
  inputTypes: EntityType[];
  risk: "local" | "network" | "external-api";
  run(input: Entity, context: TransformContext): Promise<TransformResult>;
}
