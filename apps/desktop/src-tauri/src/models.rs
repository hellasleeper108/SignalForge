use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InvestigationCase {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub priority: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Entity {
    pub id: String,
    pub case_id: String,
    pub entity_type: String,
    pub label: String,
    pub value: String,
    pub confidence: f64,
    pub tags: Vec<String>,
    pub metadata: Value,
    pub notes: String,
    pub source: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Relationship {
    pub id: String,
    pub case_id: String,
    pub source_id: String,
    pub target_id: String,
    pub label: String,
    pub weight: f64,
    pub confidence: f64,
    pub source: String,
    pub metadata: Value,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Evidence {
    pub id: String,
    pub case_id: String,
    pub entity_id: Option<String>,
    pub title: String,
    pub evidence_type: String,
    pub path: Option<String>,
    pub hash: String,
    pub metadata: Value,
    pub extracted_text: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GraphPayload {
    pub case_data: InvestigationCase,
    pub entities: Vec<Entity>,
    pub relationships: Vec<Relationship>,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Deserialize)]
pub struct NewEntity {
    pub case_id: String,
    pub entity_type: String,
    pub label: String,
    pub value: String,
    pub confidence: f64,
    pub tags: Vec<String>,
    pub metadata: Value,
    pub notes: String,
    pub source: String,
}

#[derive(Debug, Deserialize)]
pub struct NewRelationship {
    pub case_id: String,
    pub source_id: String,
    pub target_id: String,
    pub label: String,
    pub weight: f64,
    pub confidence: f64,
    pub source: String,
    pub metadata: Value,
}

#[derive(Debug, Serialize)]
pub struct TransformDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub input_types: Vec<String>,
    pub risk: String,
    pub category: String,
    pub produces: Vec<String>,
    pub requires_network: bool,
}

#[derive(Debug, Serialize, Clone)]
pub struct TransformProgress {
    pub run_id: String,
    pub transform_id: String,
    pub entity_id: String,
    pub status: String,
    pub progress: f64,
    pub message: String,
    pub severity: String,
}

#[derive(Debug)]
pub struct TransformOutput {
    pub entities: Vec<NewEntity>,
    pub relationships: Vec<PendingRelationship>,
    pub evidence: Vec<NewEvidence>,
    pub events: Vec<NewTimelineEvent>,
    pub feed: Vec<NewFeedEvent>,
}

#[derive(Debug)]
pub struct PendingRelationship {
    pub target_label: String,
    pub label: String,
    pub weight: f64,
    pub confidence: f64,
    pub metadata: Value,
}

#[derive(Debug, Serialize)]
pub struct SearchResults {
    pub entities: Vec<Entity>,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FeedEvent {
    pub id: String,
    pub case_id: String,
    pub timestamp: String,
    pub severity: String,
    pub source: String,
    pub event_type: String,
    pub entity_id: Option<String>,
    pub title: String,
    pub message: String,
    pub metadata: Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TimelineEvent {
    pub id: String,
    pub case_id: String,
    pub entity_id: Option<String>,
    pub evidence_id: Option<String>,
    pub timestamp: String,
    pub event_type: String,
    pub title: String,
    pub description: String,
    pub confidence: f64,
    pub source: String,
    pub metadata: Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub capability: String,
    pub risk: String,
    pub manifest: Value,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct EvidenceIngestRequest {
    pub case_id: String,
    pub filename: String,
    pub mime_type: String,
    pub content_base64: String,
    pub source: String,
}

#[derive(Debug)]
pub struct NewEvidence {
    pub entity_id: Option<String>,
    pub title: String,
    pub evidence_type: String,
    pub path: Option<String>,
    pub hash: String,
    pub metadata: Value,
    pub extracted_text: String,
}

#[derive(Debug)]
pub struct NewFeedEvent {
    pub severity: String,
    pub source: String,
    pub event_type: String,
    pub entity_id: Option<String>,
    pub title: String,
    pub message: String,
    pub metadata: Value,
}

#[derive(Debug)]
pub struct NewTimelineEvent {
    pub entity_id: Option<String>,
    pub evidence_id: Option<String>,
    pub timestamp: String,
    pub event_type: String,
    pub title: String,
    pub description: String,
    pub confidence: f64,
    pub source: String,
    pub metadata: Value,
}

#[derive(Debug, Serialize)]
pub struct EvidenceIngestResult {
    pub evidence: Evidence,
    pub suggested_entities: Vec<Entity>,
    pub feed_events: Vec<FeedEvent>,
}

#[derive(Debug, Deserialize)]
pub struct AdvancedSearchQuery {
    pub case_id: String,
    pub query: String,
    pub entity_types: Vec<String>,
    pub min_confidence: Option<f64>,
    pub include_semantic: bool,
}

#[derive(Debug, Serialize)]
pub struct AdvancedSearchResults {
    pub entities: Vec<Entity>,
    pub evidence: Vec<Evidence>,
    pub feed_events: Vec<FeedEvent>,
    pub timeline_events: Vec<TimelineEvent>,
    pub semantic_matches: Vec<SemanticMatch>,
}

#[derive(Debug, Serialize)]
pub struct SemanticMatch {
    pub ref_type: String,
    pub ref_id: String,
    pub label: String,
    pub score: f64,
    pub excerpt: String,
}

#[derive(Debug, Serialize)]
pub struct AiInsight {
    pub summary: String,
    pub confidence: f64,
    pub citations: Vec<String>,
    pub hypotheses: Vec<String>,
    pub next_steps: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExportRequest {
    pub case_id: String,
    pub format: String,
}

#[derive(Debug, Serialize)]
pub struct ExportResult {
    pub filename: String,
    pub mime_type: String,
    pub content: String,
}
