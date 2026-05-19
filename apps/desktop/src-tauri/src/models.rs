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
}

#[derive(Debug, Serialize, Clone)]
pub struct TransformProgress {
    pub run_id: String,
    pub transform_id: String,
    pub entity_id: String,
    pub status: String,
    pub progress: f64,
    pub message: String,
}

#[derive(Debug)]
pub struct TransformOutput {
    pub entities: Vec<NewEntity>,
    pub relationships: Vec<PendingRelationship>,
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
