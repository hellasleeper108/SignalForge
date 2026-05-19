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
}

export interface TransformProgress {
  run_id: string;
  transform_id: string;
  entity_id: string;
  status: "queued" | "running" | "completed" | "failed" | "cancelled";
  progress: number;
  message: string;
}

export interface SearchResults {
  entities: Entity[];
  evidence: Evidence[];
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
