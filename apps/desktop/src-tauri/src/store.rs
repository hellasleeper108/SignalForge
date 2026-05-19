use std::{fs, path::PathBuf};

use anyhow::Result;
use base64::Engine;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{intel, plugins};
use crate::models::*;

const MIGRATION: &str = include_str!("../migrations/001_core.sql");
const PHASE2_MIGRATION: &str = include_str!("../migrations/002_phase2.sql");

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: PathBuf) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(MIGRATION)?;
        conn.execute_batch(PHASE2_MIGRATION)?;
        let store = Self { conn };
        store.seed_if_empty()?;
        store.seed_plugins()?;
        Ok(store)
    }

    pub fn list_cases(&self) -> Result<Vec<InvestigationCase>> {
        let mut stmt = self.conn.prepare("SELECT id,title,summary,status,priority,created_at,updated_at FROM cases ORDER BY updated_at DESC")?;
        let result = stmt.query_map([], case_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into);
        result
    }

    pub fn create_case(&mut self, title: &str) -> Result<InvestigationCase> {
        let now = now();
        let case = InvestigationCase {
            id: Uuid::new_v4().to_string(),
            title: title.to_string(),
            summary: "New local-first investigation workspace.".into(),
            status: "active".into(),
            priority: "medium".into(),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        self.conn.execute(
            "INSERT INTO cases(id,title,summary,status,priority,created_at,updated_at) VALUES(?,?,?,?,?,?,?)",
            params![case.id, case.title, case.summary, case.status, case.priority, case.created_at, case.updated_at],
        )?;
        Ok(case)
    }

    pub fn get_case_graph(&self, case_id: &str) -> Result<GraphPayload> {
        let case_data = self.conn.query_row(
            "SELECT id,title,summary,status,priority,created_at,updated_at FROM cases WHERE id=?",
            params![case_id],
            case_from_row,
        )?;
        Ok(GraphPayload {
            case_data,
            entities: self.entities(case_id)?,
            relationships: self.relationships(case_id)?,
            evidence: self.evidence(case_id)?,
        })
    }

    pub fn list_feed_events(&self, case_id: &str) -> Result<Vec<FeedEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,case_id,timestamp,severity,source,event_type,entity_id,title,message,metadata FROM feed_events WHERE case_id=? ORDER BY timestamp DESC LIMIT 100",
        )?;
        let result = stmt.query_map(params![case_id], feed_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into);
        result
    }

    pub fn list_timeline_events(&self, case_id: &str) -> Result<Vec<TimelineEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,case_id,entity_id,evidence_id,timestamp,event_type,title,description,confidence,source,metadata FROM timeline_events WHERE case_id=? ORDER BY timestamp ASC",
        )?;
        let result = stmt.query_map(params![case_id], timeline_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into);
        result
    }

    pub fn list_plugins(&self) -> Result<Vec<PluginManifest>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,name,version,description,capability,risk,manifest,enabled,created_at FROM plugins ORDER BY capability,name",
        )?;
        let result = stmt.query_map([], plugin_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into);
        result
    }

    pub fn get_entity(&self, entity_id: &str) -> Result<Entity> {
        self.conn.query_row(
            "SELECT id,case_id,entity_type,label,value,confidence,tags,metadata,notes,source,created_at,updated_at FROM entities WHERE id=?",
            params![entity_id],
            entity_from_row,
        ).map_err(Into::into)
    }

    pub fn add_entity(&mut self, input: NewEntity) -> Result<Entity> {
        let now = now();
        let entity = Entity {
            id: Uuid::new_v4().to_string(),
            case_id: input.case_id,
            entity_type: input.entity_type,
            label: input.label,
            value: input.value,
            confidence: input.confidence,
            tags: input.tags,
            metadata: input.metadata,
            notes: input.notes,
            source: input.source,
            created_at: now.clone(),
            updated_at: now,
        };
        self.insert_entity(&entity)?;
        Ok(entity)
    }

    pub fn add_relationship(&mut self, input: NewRelationship) -> Result<Relationship> {
        let rel = Relationship {
            id: Uuid::new_v4().to_string(),
            case_id: input.case_id,
            source_id: input.source_id,
            target_id: input.target_id,
            label: input.label,
            weight: input.weight,
            confidence: input.confidence,
            source: input.source,
            metadata: input.metadata,
            created_at: now(),
        };
        self.insert_relationship(&rel)?;
        Ok(rel)
    }

    pub fn create_transform_run(&mut self, run_id: &str, case_id: &str, entity_id: &str, transform_id: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO transform_runs(id,case_id,transform_id,input_entity_id,status,progress,log,created_at) VALUES(?,?,?,?,?,?,?,?)",
            params![run_id, case_id, transform_id, entity_id, "running", 0.0, "[]", now()],
        )?;
        Ok(())
    }

    pub fn complete_transform_run(&mut self, run_id: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE transform_runs SET status='completed',progress=1,completed_at=? WHERE id=?",
            params![now(), run_id],
        )?;
        Ok(())
    }

    pub fn apply_transform_output(&mut self, case_id: &str, source_entity_id: &str, transform_id: &str, mut output: TransformOutput) -> Result<()> {
        let mut inserted_entities = Vec::new();
        for entity in &mut output.entities {
            entity.case_id = case_id.to_string();
            entity.source = transform_id.to_string();
            let inserted = self.add_entity(NewEntity {
                case_id: case_id.to_string(),
                entity_type: entity.entity_type.clone(),
                label: entity.label.clone(),
                value: entity.value.clone(),
                confidence: entity.confidence,
                tags: entity.tags.clone(),
                metadata: entity.metadata.clone(),
                notes: entity.notes.clone(),
                source: transform_id.to_string(),
            })?;
            inserted_entities.push(inserted.clone());
            for pending in output.relationships.iter().filter(|rel| rel.target_label == inserted.label) {
                let _ = self.add_relationship(NewRelationship {
                    case_id: case_id.to_string(),
                    source_id: source_entity_id.to_string(),
                    target_id: inserted.id.clone(),
                    label: pending.label.clone(),
                    weight: pending.weight,
                    confidence: pending.confidence,
                    source: transform_id.to_string(),
                    metadata: pending.metadata.clone(),
                })?;
            }
        }
        for evidence in output.evidence {
            let inserted = self.add_evidence(case_id, evidence)?;
            self.add_feed_event(case_id, NewFeedEvent {
                severity: "info".into(),
                source: transform_id.into(),
                event_type: "evidence".into(),
                entity_id: Some(source_entity_id.into()),
                title: "Evidence artifact emitted".into(),
                message: inserted.title,
                metadata: json!({"evidence_id": inserted.id}),
            })?;
        }
        for event in output.events {
            self.add_timeline_event(case_id, event)?;
        }
        for event in output.feed {
            self.add_feed_event(case_id, event)?;
        }
        self.add_feed_event(case_id, NewFeedEvent {
            severity: "info".into(),
            source: transform_id.into(),
            event_type: "graph-change".into(),
            entity_id: Some(source_entity_id.into()),
            title: "Transform output applied".into(),
            message: format!("Added {} entities from {transform_id}", inserted_entities.len()),
            metadata: json!({"new_entities": inserted_entities.iter().map(|e| e.id.clone()).collect::<Vec<_>>()}),
        })?;
        Ok(())
    }

    pub fn ingest_evidence(&mut self, request: EvidenceIngestRequest) -> Result<EvidenceIngestResult> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(request.content_base64.as_bytes())?;
        let hash = intel::sha256_hex(&bytes);
        let extracted_text = intel::extract_text(&request.filename, &request.mime_type, &bytes);
        let evidence = self.add_evidence(&request.case_id, NewEvidence {
            entity_id: None,
            title: request.filename.clone(),
            evidence_type: classify_evidence(&request.filename, &request.mime_type),
            path: None,
            hash,
            metadata: json!({
                "mime": request.mime_type,
                "bytes": bytes.len(),
                "source": request.source,
                "pipeline": "signalforge.evidence.ingest",
                "ocr": "local-adapter-boundary",
                "cloud_used": false
            }),
            extracted_text: extracted_text.clone(),
        })?;

        let mut suggested_entities = Vec::new();
        for extracted in intel::extract_entities(&extracted_text) {
            let created = self.add_entity(intel::entity_to_new(&request.case_id, &extracted, "evidence-ingest"))?;
            self.add_timeline_event(&request.case_id, NewTimelineEvent {
                entity_id: Some(created.id.clone()),
                evidence_id: Some(evidence.id.clone()),
                timestamp: now(),
                event_type: "entity-extracted".into(),
                title: format!("Suggested {}", created.entity_type),
                description: format!("{} extracted from {}", created.label, evidence.title),
                confidence: created.confidence,
                source: "evidence-ingest".into(),
                metadata: json!({"review_required": true}),
            })?;
            suggested_entities.push(created);
        }

        self.upsert_embedding(&request.case_id, "evidence", &evidence.id, "local-hash-32", &extracted_text)?;
        let feed = self.add_feed_event(&request.case_id, NewFeedEvent {
            severity: if suggested_entities.is_empty() { "info".into() } else { "medium".into() },
            source: "evidence-ingest".into(),
            event_type: "evidence".into(),
            entity_id: None,
            title: "Evidence ingested".into(),
            message: format!("{} stored locally; {} suggested entities", evidence.title, suggested_entities.len()),
            metadata: json!({"evidence_id": evidence.id, "suggested_entities": suggested_entities.len()}),
        })?;
        Ok(EvidenceIngestResult {
            evidence,
            suggested_entities,
            feed_events: vec![feed],
        })
    }

    pub fn search(&self, case_id: &str, query: &str) -> Result<SearchResults> {
        let like = format!("%{}%", query.replace('%', ""));
        let mut estmt = self.conn.prepare(
            "SELECT id,case_id,entity_type,label,value,confidence,tags,metadata,notes,source,created_at,updated_at
             FROM entities WHERE case_id=? AND (label LIKE ? OR value LIKE ? OR notes LIKE ? OR tags LIKE ?) ORDER BY confidence DESC LIMIT 30",
        )?;
        let entities = estmt
            .query_map(params![case_id, like, like, like, like], entity_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut vstmt = self.conn.prepare(
            "SELECT id,case_id,entity_id,title,evidence_type,path,hash,metadata,extracted_text,created_at
             FROM evidence WHERE case_id=? AND (title LIKE ? OR extracted_text LIKE ? OR metadata LIKE ?) LIMIT 20",
        )?;
        let evidence = vstmt
            .query_map(params![case_id, like, like, like], evidence_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(SearchResults { entities, evidence })
    }

    pub fn advanced_search(&self, query: AdvancedSearchQuery) -> Result<AdvancedSearchResults> {
        let like = format!("%{}%", query.query.replace('%', ""));
        let min_confidence = query.min_confidence.unwrap_or(0.0);
        let mut entities = self.search(&query.case_id, &query.query)?.entities;
        entities.retain(|entity| {
            entity.confidence >= min_confidence
                && (query.entity_types.is_empty() || query.entity_types.contains(&entity.entity_type))
        });

        let evidence = self.search(&query.case_id, &query.query)?.evidence;

        let mut fstmt = self.conn.prepare(
            "SELECT id,case_id,timestamp,severity,source,event_type,entity_id,title,message,metadata
             FROM feed_events WHERE case_id=? AND (title LIKE ? OR message LIKE ? OR source LIKE ?) ORDER BY timestamp DESC LIMIT 30",
        )?;
        let feed_events = fstmt
            .query_map(params![query.case_id, like, like, like], feed_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut tstmt = self.conn.prepare(
            "SELECT id,case_id,entity_id,evidence_id,timestamp,event_type,title,description,confidence,source,metadata
             FROM timeline_events WHERE case_id=? AND (title LIKE ? OR description LIKE ? OR source LIKE ?) ORDER BY timestamp DESC LIMIT 30",
        )?;
        let timeline_events = tstmt
            .query_map(params![query.case_id, like, like, like], timeline_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let semantic_matches = if query.include_semantic {
            self.semantic_search(&query.case_id, &query.query)?
        } else {
            Vec::new()
        };

        Ok(AdvancedSearchResults {
            entities,
            evidence,
            feed_events,
            timeline_events,
            semantic_matches,
        })
    }

    pub fn ai_insight(&self, case_id: &str) -> Result<AiInsight> {
        let graph = self.get_case_graph(case_id)?;
        let suspicious = graph.relationships.iter().filter(|rel| rel.weight >= 1.4).count();
        let citations = graph.entities.iter().take(5).map(|entity| entity.id.clone()).collect::<Vec<_>>();
        Ok(AiInsight {
            summary: format!(
                "{} has {} entities, {} relationships, {} evidence artifacts, and {} high-weight relationship pivots. Local-only analysis suggests prioritizing infrastructure provenance, alias reuse, and event timing.",
                graph.case_data.title,
                graph.entities.len(),
                graph.relationships.len(),
                graph.evidence.len(),
                suspicious
            ),
            confidence: 0.68,
            citations,
            hypotheses: vec![
                "Alias reuse may connect the username, email address, and infrastructure records.".into(),
                "Certificate and archive timing may identify operational windows.".into(),
                "Funding and claimed-location edges need stronger source attribution before reporting.".into(),
            ],
            next_steps: vec![
                "Run DNS, Whois, and SSL transforms on domain and IP nodes.".into(),
                "Ingest screenshots or HTML captures to extract additional observables.".into(),
                "Review suggested entities before promoting them to findings.".into(),
            ],
        })
    }

    pub fn export_case(&self, request: ExportRequest) -> Result<ExportResult> {
        let graph = self.get_case_graph(&request.case_id)?;
        let timeline = self.list_timeline_events(&request.case_id)?;
        if request.format == "json" {
            return Ok(ExportResult {
                filename: format!("{}-signalforge-export.json", graph.case_data.id),
                mime_type: "application/json".into(),
                content: serde_json::to_string_pretty(&json!({
                    "case": graph.case_data,
                    "entities": graph.entities,
                    "relationships": graph.relationships,
                    "evidence": graph.evidence,
                    "timeline": timeline
                }))?,
            });
        }

        let mut content = format!("# {}\n\n{}\n\n", graph.case_data.title, graph.case_data.summary);
        content.push_str("## Entities\n\n");
        for entity in &graph.entities {
            content.push_str(&format!("- **{}** `{}` confidence {:.0}% source `{}`\n", entity.label, entity.entity_type, entity.confidence * 100.0, entity.source));
        }
        content.push_str("\n## Relationships\n\n");
        for rel in &graph.relationships {
            content.push_str(&format!("- `{}` -> `{}`: {} ({:.0}%)\n", rel.source_id, rel.target_id, rel.label, rel.confidence * 100.0));
        }
        content.push_str("\n## Evidence\n\n");
        for item in &graph.evidence {
            content.push_str(&format!("- **{}** `{}` hash `{}`\n", item.title, item.evidence_type, item.hash));
        }
        content.push_str("\n## Timeline\n\n");
        for item in &timeline {
            content.push_str(&format!("- {}: **{}** - {}\n", item.timestamp, item.title, item.description));
        }
        Ok(ExportResult {
            filename: format!("{}-signalforge-report.md", graph.case_data.id),
            mime_type: "text/markdown".into(),
            content,
        })
    }

    fn entities(&self, case_id: &str) -> Result<Vec<Entity>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,case_id,entity_type,label,value,confidence,tags,metadata,notes,source,created_at,updated_at FROM entities WHERE case_id=? ORDER BY created_at",
        )?;
        let result = stmt.query_map(params![case_id], entity_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into);
        result
    }

    fn relationships(&self, case_id: &str) -> Result<Vec<Relationship>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,case_id,source_id,target_id,label,weight,confidence,source,metadata,created_at FROM relationships WHERE case_id=? ORDER BY created_at",
        )?;
        let result = stmt.query_map(params![case_id], relationship_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into);
        result
    }

    fn evidence(&self, case_id: &str) -> Result<Vec<Evidence>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,case_id,entity_id,title,evidence_type,path,hash,metadata,extracted_text,created_at FROM evidence WHERE case_id=? ORDER BY created_at DESC",
        )?;
        let result = stmt.query_map(params![case_id], evidence_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into);
        result
    }

    fn insert_entity(&self, e: &Entity) -> Result<()> {
        self.conn.execute(
            "INSERT INTO entities(id,case_id,entity_type,label,value,confidence,tags,metadata,notes,source,created_at,updated_at) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
            params![e.id, e.case_id, e.entity_type, e.label, e.value, e.confidence, json_text(&e.tags)?, json_text(&e.metadata)?, e.notes, e.source, e.created_at, e.updated_at],
        )?;
        Ok(())
    }

    fn insert_relationship(&self, r: &Relationship) -> Result<()> {
        self.conn.execute(
            "INSERT INTO relationships(id,case_id,source_id,target_id,label,weight,confidence,source,metadata,created_at) VALUES(?,?,?,?,?,?,?,?,?,?)",
            params![r.id, r.case_id, r.source_id, r.target_id, r.label, r.weight, r.confidence, r.source, json_text(&r.metadata)?, r.created_at],
        )?;
        Ok(())
    }

    fn insert_evidence(&self, evidence: &Evidence) -> Result<()> {
        self.conn.execute(
            "INSERT INTO evidence(id,case_id,entity_id,title,evidence_type,path,hash,metadata,extracted_text,created_at) VALUES(?,?,?,?,?,?,?,?,?,?)",
            params![evidence.id, evidence.case_id, evidence.entity_id, evidence.title, evidence.evidence_type, evidence.path, evidence.hash, json_text(&evidence.metadata)?, evidence.extracted_text, evidence.created_at],
        )?;
        Ok(())
    }

    fn add_evidence(&self, case_id: &str, input: NewEvidence) -> Result<Evidence> {
        let evidence = Evidence {
            id: Uuid::new_v4().to_string(),
            case_id: case_id.into(),
            entity_id: input.entity_id,
            title: input.title,
            evidence_type: input.evidence_type,
            path: input.path,
            hash: input.hash,
            metadata: input.metadata,
            extracted_text: input.extracted_text,
            created_at: now(),
        };
        self.insert_evidence(&evidence)?;
        Ok(evidence)
    }

    fn add_feed_event(&self, case_id: &str, input: NewFeedEvent) -> Result<FeedEvent> {
        let event = FeedEvent {
            id: Uuid::new_v4().to_string(),
            case_id: case_id.into(),
            timestamp: now(),
            severity: input.severity,
            source: input.source,
            event_type: input.event_type,
            entity_id: input.entity_id,
            title: input.title,
            message: input.message,
            metadata: input.metadata,
        };
        self.conn.execute(
            "INSERT INTO feed_events(id,case_id,timestamp,severity,source,event_type,entity_id,title,message,metadata) VALUES(?,?,?,?,?,?,?,?,?,?)",
            params![event.id, event.case_id, event.timestamp, event.severity, event.source, event.event_type, event.entity_id, event.title, event.message, json_text(&event.metadata)?],
        )?;
        Ok(event)
    }

    fn add_timeline_event(&self, case_id: &str, input: NewTimelineEvent) -> Result<TimelineEvent> {
        let event = TimelineEvent {
            id: Uuid::new_v4().to_string(),
            case_id: case_id.into(),
            entity_id: input.entity_id,
            evidence_id: input.evidence_id,
            timestamp: input.timestamp,
            event_type: input.event_type,
            title: input.title,
            description: input.description,
            confidence: input.confidence,
            source: input.source,
            metadata: input.metadata,
        };
        self.conn.execute(
            "INSERT INTO timeline_events(id,case_id,entity_id,evidence_id,timestamp,event_type,title,description,confidence,source,metadata) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
            params![event.id, event.case_id, event.entity_id, event.evidence_id, event.timestamp, event.event_type, event.title, event.description, event.confidence, event.source, json_text(&event.metadata)?],
        )?;
        Ok(event)
    }

    fn upsert_embedding(&self, case_id: &str, ref_type: &str, ref_id: &str, model: &str, text: &str) -> Result<()> {
        let vector = intel::embedding(text);
        self.conn.execute(
            "INSERT INTO embeddings(id,case_id,ref_type,ref_id,model,vector,text,created_at) VALUES(?,?,?,?,?,?,?,?)",
            params![Uuid::new_v4().to_string(), case_id, ref_type, ref_id, model, json_text(&vector)?, text, now()],
        )?;
        Ok(())
    }

    fn semantic_search(&self, case_id: &str, query: &str) -> Result<Vec<SemanticMatch>> {
        let qvec = intel::embedding(query);
        let mut stmt = self.conn.prepare("SELECT ref_type,ref_id,text,vector FROM embeddings WHERE case_id=? LIMIT 200")?;
        let mut matches = stmt
            .query_map(params![case_id], |row| {
                let vector: Vec<f64> = parse_json(row.get(3)?)?;
                let text: String = row.get(2)?;
                let label = text.lines().next().unwrap_or("").chars().take(80).collect::<String>();
                Ok(SemanticMatch {
                    ref_type: row.get(0)?,
                    ref_id: row.get(1)?,
                    label,
                    score: intel::cosine(&qvec, &vector),
                    excerpt: text.chars().take(180).collect(),
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        matches.sort_by(|left, right| right.score.partial_cmp(&left.score).unwrap_or(std::cmp::Ordering::Equal));
        matches.truncate(8);
        Ok(matches)
    }

    fn seed_plugins(&self) -> Result<()> {
        let exists: Option<String> = self.conn.query_row("SELECT id FROM plugins LIMIT 1", [], |r| r.get(0)).optional()?;
        if exists.is_some() {
            return Ok(());
        }
        let now = now();
        for plugin in plugins::builtin_manifests(&now) {
            self.conn.execute(
                "INSERT INTO plugins(id,name,version,description,capability,risk,manifest,enabled,created_at) VALUES(?,?,?,?,?,?,?,?,?)",
                params![plugin.id, plugin.name, plugin.version, plugin.description, plugin.capability, plugin.risk, json_text(&plugin.manifest)?, plugin.enabled as i64, plugin.created_at],
            )?;
        }
        Ok(())
    }

    fn seed_if_empty(&self) -> Result<()> {
        let exists: Option<String> = self.conn.query_row("SELECT id FROM cases LIMIT 1", [], |r| r.get(0)).optional()?;
        if exists.is_some() {
            return Ok(());
        }
        let case_id = "case-shadow-harbor".to_string();
        let now = now();
        self.conn.execute(
            "INSERT INTO cases(id,title,summary,status,priority,created_at,updated_at) VALUES(?,?,?,?,?,?,?)",
            params![case_id, "Shadow Harbor Leak", "Seed case: leaked infrastructure, reused aliases, and suspicious hosting overlap.", "active", "high", now, now],
        )?;

        let seed = vec![
            ("ent-person-ada", "Person", "Ada Cross", "Ada Cross", 0.81, json!(["subject", "identity"])),
            ("ent-user-night", "Username", "nightforge", "nightforge", 0.88, json!(["alias", "pivot"])),
            ("ent-email-proton", "Email", "nightforge@proton.me", "nightforge@proton.me", 0.76, json!(["contact"])),
            ("ent-domain", "Domain", "blackquay.dev", "blackquay.dev", 0.91, json!(["infrastructure", "web"])),
            ("ent-ip", "IP Address", "185.199.110.153", "185.199.110.153", 0.74, json!(["hosting"])),
            ("ent-org", "Organization", "Black Quay Research", "Black Quay Research", 0.62, json!(["front"])),
            ("ent-loc", "Location", "Reykjavik", "64.1466,-21.9426", 0.57, json!(["geo"])),
            ("ent-wallet", "Cryptocurrency Wallet", "bc1q9x...forge", "bc1q9x4zk6k3signalforge", 0.69, json!(["funding"])),
            ("ent-event", "Event", "Certificate renewed", "2026-04-21T08:22:00Z", 0.83, json!(["timeline", "ssl"])),
        ];
        for (id, ty, label, value, confidence, tags) in seed {
            self.insert_entity(&Entity {
                id: id.into(),
                case_id: case_id.clone(),
                entity_type: ty.into(),
                label: label.into(),
                value: value.into(),
                confidence,
                tags: serde_json::from_value(tags)?,
                metadata: json!({"seeded": true, "source_url": "local://sample-data"}),
                notes: "Seeded analytic pivot for MVP validation.".into(),
                source: "sample-dataset".into(),
                created_at: now.clone(),
                updated_at: now.clone(),
            })?;
        }
        for (sid, tid, label, weight) in [
            ("ent-person-ada", "ent-user-night", "uses", 2.0),
            ("ent-user-night", "ent-email-proton", "registered", 1.4),
            ("ent-email-proton", "ent-domain", "whois contact", 1.7),
            ("ent-domain", "ent-ip", "resolves to", 1.2),
            ("ent-org", "ent-domain", "operates", 1.5),
            ("ent-domain", "ent-event", "observed event", 1.0),
            ("ent-wallet", "ent-org", "funds", 0.9),
            ("ent-loc", "ent-org", "claimed location", 0.7),
        ] {
            self.insert_relationship(&Relationship {
                id: Uuid::new_v4().to_string(),
                case_id: case_id.clone(),
                source_id: sid.into(),
                target_id: tid.into(),
                label: label.into(),
                weight,
                confidence: 0.76,
                source: "sample-dataset".into(),
                metadata: json!({"seeded": true}),
                created_at: now.clone(),
            })?;
        }
        let mut hasher = Sha256::new();
        hasher.update(b"Shadow Harbor seed evidence");
        self.insert_evidence(&Evidence {
            id: "ev-seed-note".into(),
            case_id: case_id.clone(),
            entity_id: Some("ent-domain".into()),
            title: "Wayback capture summary".into(),
            evidence_type: "web-archive".into(),
            path: None,
            hash: format!("{:x}", hasher.finalize()),
            metadata: json!({"parser": "seed", "mime": "text/plain"}),
            extracted_text: "Archived landing page references nightforge and blackquay.dev CDN paths.".into(),
            created_at: now.clone(),
        })?;
        self.add_timeline_event(&case_id, NewTimelineEvent {
            entity_id: Some("ent-event".into()),
            evidence_id: Some("ev-seed-note".into()),
            timestamp: "2026-04-21T08:22:00Z".into(),
            event_type: "ssl".into(),
            title: "Certificate renewed".into(),
            description: "Seed event linking blackquay.dev certificate renewal to archive evidence.".into(),
            confidence: 0.83,
            source: "sample-dataset".into(),
            metadata: json!({"seeded": true}),
        })?;
        self.add_feed_event(&case_id, NewFeedEvent {
            severity: "medium".into(),
            source: "sample-dataset".into(),
            event_type: "case-seed".into(),
            entity_id: Some("ent-domain".into()),
            title: "Seed investigation loaded".into(),
            message: "Shadow Harbor graph, evidence, and timeline are ready for Phase 2 enrichment.".into(),
            metadata: json!({"seeded": true}),
        })?;
        self.upsert_embedding(&case_id, "evidence", "ev-seed-note", "local-hash-32", "Archived landing page references nightforge and blackquay.dev CDN paths.")?;
        Ok(())
    }
}

fn classify_evidence(filename: &str, mime_type: &str) -> String {
    let lower = filename.to_lowercase();
    if lower.ends_with(".pdf") {
        "pdf".into()
    } else if mime_type.starts_with("image/") {
        "image".into()
    } else if lower.ends_with(".csv") {
        "csv".into()
    } else if lower.ends_with(".json") {
        "json".into()
    } else if lower.ends_with(".html") {
        "html".into()
    } else if lower.ends_with(".zip") {
        "archive".into()
    } else {
        "text".into()
    }
}

fn now() -> String {
    Utc::now().to_rfc3339()
}

fn json_text<T: serde::Serialize>(value: &T) -> Result<String> {
    Ok(serde_json::to_string(value)?)
}

fn parse_json<T: serde::de::DeserializeOwned>(s: String) -> rusqlite::Result<T> {
    serde_json::from_str(&s).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn case_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<InvestigationCase> {
    Ok(InvestigationCase {
        id: row.get(0)?,
        title: row.get(1)?,
        summary: row.get(2)?,
        status: row.get(3)?,
        priority: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

fn entity_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Entity> {
    Ok(Entity {
        id: row.get(0)?,
        case_id: row.get(1)?,
        entity_type: row.get(2)?,
        label: row.get(3)?,
        value: row.get(4)?,
        confidence: row.get(5)?,
        tags: parse_json(row.get(6)?)?,
        metadata: parse_json(row.get(7)?)?,
        notes: row.get(8)?,
        source: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn relationship_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Relationship> {
    Ok(Relationship {
        id: row.get(0)?,
        case_id: row.get(1)?,
        source_id: row.get(2)?,
        target_id: row.get(3)?,
        label: row.get(4)?,
        weight: row.get(5)?,
        confidence: row.get(6)?,
        source: row.get(7)?,
        metadata: parse_json(row.get(8)?)?,
        created_at: row.get(9)?,
    })
}

fn evidence_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Evidence> {
    Ok(Evidence {
        id: row.get(0)?,
        case_id: row.get(1)?,
        entity_id: row.get(2)?,
        title: row.get(3)?,
        evidence_type: row.get(4)?,
        path: row.get(5)?,
        hash: row.get(6)?,
        metadata: parse_json(row.get(7)?)?,
        extracted_text: row.get(8)?,
        created_at: row.get(9)?,
    })
}

fn feed_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<FeedEvent> {
    Ok(FeedEvent {
        id: row.get(0)?,
        case_id: row.get(1)?,
        timestamp: row.get(2)?,
        severity: row.get(3)?,
        source: row.get(4)?,
        event_type: row.get(5)?,
        entity_id: row.get(6)?,
        title: row.get(7)?,
        message: row.get(8)?,
        metadata: parse_json(row.get(9)?)?,
    })
}

fn timeline_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TimelineEvent> {
    Ok(TimelineEvent {
        id: row.get(0)?,
        case_id: row.get(1)?,
        entity_id: row.get(2)?,
        evidence_id: row.get(3)?,
        timestamp: row.get(4)?,
        event_type: row.get(5)?,
        title: row.get(6)?,
        description: row.get(7)?,
        confidence: row.get(8)?,
        source: row.get(9)?,
        metadata: parse_json(row.get(10)?)?,
    })
}

fn plugin_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PluginManifest> {
    let enabled: i64 = row.get(7)?;
    Ok(PluginManifest {
        id: row.get(0)?,
        name: row.get(1)?,
        version: row.get(2)?,
        description: row.get(3)?,
        capability: row.get(4)?,
        risk: row.get(5)?,
        manifest: parse_json(row.get(6)?)?,
        enabled: enabled == 1,
        created_at: row.get(8)?,
    })
}
