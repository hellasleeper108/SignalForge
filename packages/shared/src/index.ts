export type CaseStatus = "active" | "paused" | "archived";
export type EntityType =
  | "Person"
  | "Username"
  | "Email"
  | "Domain"
  | "IP Address"
  | "Phone Number"
  | "Organization"
  | "Location"
  | "Cryptocurrency Wallet"
  | "Social Account"
  | "Image"
  | "Document"
  | "Event"
  | "Vehicle"
  | "Website"
  | "Infrastructure Node";

export interface InvestigationCase {
  id: string;
  title: string;
  summary: string;
  status: CaseStatus;
  priority: "low" | "medium" | "high" | "critical";
  created_at: string;
  updated_at: string;
}

export interface Entity {
  id: string;
  case_id: string;
  entity_type: EntityType;
  label: string;
  value: string;
  confidence: number;
  tags: string[];
  metadata: Record<string, unknown>;
  notes: string;
  source: string;
  created_at: string;
  updated_at: string;
}

export interface Relationship {
  id: string;
  case_id: string;
  source_id: string;
  target_id: string;
  label: string;
  weight: number;
  confidence: number;
  source: string;
  metadata: Record<string, unknown>;
  created_at: string;
}

export interface Evidence {
  id: string;
  case_id: string;
  entity_id?: string | null;
  title: string;
  evidence_type: string;
  path?: string | null;
  hash: string;
  metadata: Record<string, unknown>;
  extracted_text: string;
  created_at: string;
}

export interface GraphPayload {
  case_data: InvestigationCase;
  entities: Entity[];
  relationships: Relationship[];
  evidence: Evidence[];
}

export interface TransformDefinition {
  id: string;
  name: string;
  description: string;
  input_types: EntityType[];
  risk: "local" | "network" | "external-api";
  category: string;
  produces: string[];
  requires_network: boolean;
}

export interface TransformProgress {
  run_id: string;
  transform_id: string;
  entity_id: string;
  status: "queued" | "running" | "completed" | "failed" | "cancelled";
  progress: number;
  message: string;
  severity: string;
}

export interface SearchResults {
  entities: Entity[];
  evidence: Evidence[];
}

export interface FeedEvent {
  id: string;
  case_id: string;
  timestamp: string;
  severity: "info" | "medium" | "high" | "critical" | string;
  source: string;
  event_type: string;
  entity_id?: string | null;
  title: string;
  message: string;
  metadata: Record<string, unknown>;
}

export interface TimelineEvent {
  id: string;
  case_id: string;
  entity_id?: string | null;
  evidence_id?: string | null;
  timestamp: string;
  event_type: string;
  title: string;
  description: string;
  confidence: number;
  source: string;
  metadata: Record<string, unknown>;
}

export interface PluginManifest {
  id: string;
  name: string;
  version: string;
  description: string;
  capability: string;
  risk: string;
  manifest: Record<string, unknown>;
  enabled: boolean;
  created_at: string;
}

export interface EvidenceIngestRequest {
  case_id: string;
  filename: string;
  mime_type: string;
  content_base64: string;
  source: string;
}

export interface EvidenceIngestResult {
  evidence: Evidence;
  suggested_entities: Entity[];
  feed_events: FeedEvent[];
}

export interface AdvancedSearchQuery {
  case_id: string;
  query: string;
  entity_types: string[];
  min_confidence?: number | null;
  include_semantic: boolean;
}

export interface SemanticMatch {
  ref_type: string;
  ref_id: string;
  label: string;
  score: number;
  excerpt: string;
}

export interface AdvancedSearchResults {
  entities: Entity[];
  evidence: Evidence[];
  feed_events: FeedEvent[];
  timeline_events: TimelineEvent[];
  semantic_matches: SemanticMatch[];
}

export interface AiInsight {
  summary: string;
  confidence: number;
  citations: string[];
  hypotheses: string[];
  next_steps: string[];
}

export interface ExportRequest {
  case_id: string;
  format: "markdown" | "json" | string;
}

export interface ExportResult {
  filename: string;
  mime_type: string;
  content: string;
}

export const ENTITY_TYPES: EntityType[] = [
  "Person",
  "Username",
  "Email",
  "Domain",
  "IP Address",
  "Phone Number",
  "Organization",
  "Location",
  "Cryptocurrency Wallet",
  "Social Account",
  "Image",
  "Document",
  "Event",
  "Vehicle",
  "Website",
  "Infrastructure Node"
];
