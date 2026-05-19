use std::{fs, path::PathBuf};

use anyhow::Result;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::models::*;

const MIGRATION: &str = include_str!("../migrations/001_core.sql");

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
        let store = Self { conn };
        store.seed_if_empty()?;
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
        Ok(())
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
            case_id,
            entity_id: Some("ent-domain".into()),
            title: "Wayback capture summary".into(),
            evidence_type: "web-archive".into(),
            path: None,
            hash: format!("{:x}", hasher.finalize()),
            metadata: json!({"parser": "seed", "mime": "text/plain"}),
            extracted_text: "Archived landing page references nightforge and blackquay.dev CDN paths.".into(),
            created_at: now,
        })?;
        Ok(())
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
