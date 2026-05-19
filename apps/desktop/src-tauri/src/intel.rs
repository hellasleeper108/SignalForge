use regex::Regex;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::models::{NewEntity, NewFeedEvent};

#[derive(Debug, Clone)]
pub struct ExtractedEntity {
    pub entity_type: String,
    pub label: String,
    pub value: String,
    pub confidence: f64,
    pub tags: Vec<String>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

pub fn extract_text(filename: &str, mime_type: &str, bytes: &[u8]) -> String {
    let lower = filename.to_lowercase();
    if mime_type.starts_with("text/")
        || lower.ends_with(".txt")
        || lower.ends_with(".csv")
        || lower.ends_with(".json")
        || lower.ends_with(".html")
        || lower.ends_with(".md")
    {
        String::from_utf8_lossy(bytes).to_string()
    } else if lower.ends_with(".pdf") {
        "[PDF text extraction placeholder] Install a PDF parser adapter to extract full text locally.".into()
    } else if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".webp") {
        "[OCR placeholder] Tesseract adapter boundary created; no cloud OCR was used.".into()
    } else if lower.ends_with(".zip") {
        "[Archive placeholder] ZIP accepted for hashing and provenance; archive expansion is isolated for future sandbox parser.".into()
    } else {
        String::new()
    }
}

pub fn extract_entities(text: &str) -> Vec<ExtractedEntity> {
    let patterns = [
        ("Email", r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b", 0.86, vec!["extracted", "email"]),
        ("IP Address", r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b", 0.82, vec!["extracted", "network"]),
        ("Domain", r"(?i)\b(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+(?:com|net|org|io|dev|me|co|us|info|biz)\b", 0.78, vec!["extracted", "domain"]),
        ("Cryptocurrency Wallet", r"\b(?:bc1|[13])[a-zA-HJ-NP-Z0-9]{25,62}\b", 0.72, vec!["extracted", "wallet"]),
        ("Phone Number", r"\+?[0-9][0-9 .()/-]{7,}[0-9]", 0.58, vec!["extracted", "phone"]),
        ("Username", r"(?m)(?:@|user(?:name)?[:=]\s*)([A-Za-z0-9_][A-Za-z0-9_.-]{2,31})\b", 0.54, vec!["extracted", "username"]),
    ];

    let mut found = Vec::new();
    for (entity_type, pattern, confidence, tags) in patterns {
        let Ok(regex) = Regex::new(pattern) else { continue };
        for cap in regex.captures_iter(text) {
            let value = cap.get(1).or_else(|| cap.get(0)).map(|m| m.as_str().trim().trim_matches(['.', ',', ';', ')', '('])).unwrap_or_default();
            if value.len() < 3 || found.iter().any(|item: &ExtractedEntity| item.value.eq_ignore_ascii_case(value)) {
                continue;
            }
            found.push(ExtractedEntity {
                entity_type: entity_type.into(),
                label: value.to_string(),
                value: value.to_string(),
                confidence,
                tags: tags.iter().map(|tag| tag.to_string()).collect(),
            });
        }
    }
    found
}

pub fn entity_to_new(case_id: &str, extracted: &ExtractedEntity, source: &str) -> NewEntity {
    NewEntity {
        case_id: case_id.into(),
        entity_type: extracted.entity_type.clone(),
        label: extracted.label.clone(),
        value: extracted.value.clone(),
        confidence: extracted.confidence,
        tags: extracted.tags.clone(),
        metadata: json!({"parser": "signalforge.extractors", "review_required": true}),
        notes: "Suggested from evidence ingestion. Review before using as an asserted finding.".into(),
        source: source.into(),
    }
}

pub fn embedding(text: &str) -> Vec<f64> {
    let mut vector = vec![0.0; 32];
    for (index, byte) in text.bytes().enumerate() {
        vector[index % 32] += (byte as f64) / 255.0;
    }
    let norm = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
    if norm > 0.0 {
        for value in &mut vector {
            *value /= norm;
        }
    }
    vector
}

pub fn cosine(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(left, right)| left * right).sum()
}

pub fn discovery_event(source: &str, entity_id: Option<String>, title: &str, message: &str) -> NewFeedEvent {
    NewFeedEvent {
        severity: "info".into(),
        source: source.into(),
        event_type: "discovery".into(),
        entity_id,
        title: title.into(),
        message: message.into(),
        metadata: json!({"local_only": true}),
    }
}
