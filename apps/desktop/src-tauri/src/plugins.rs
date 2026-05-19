use serde_json::json;

use crate::models::PluginManifest;

pub fn builtin_manifests(now: &str) -> Vec<PluginManifest> {
    vec![
        PluginManifest {
            id: "plugin.transform.sherlock".into(),
            name: "Sherlock Adapter".into(),
            version: "0.1.0".into(),
            description: "Username pivot adapter boundary for local Sherlock execution.".into(),
            capability: "transform".into(),
            risk: "subprocess".into(),
            manifest: json!({
                "entry": "transforms/sherlock",
                "input_types": ["Username"],
                "permissions": ["network:explicit", "subprocess:allowlisted"],
                "sandbox": "planned"
            }),
            enabled: true,
            created_at: now.into(),
        },
        PluginManifest {
            id: "plugin.evidence.tesseract".into(),
            name: "Tesseract OCR Parser".into(),
            version: "0.1.0".into(),
            description: "Local OCR parser capability for screenshots and scanned documents.".into(),
            capability: "evidence-parser".into(),
            risk: "local".into(),
            manifest: json!({
                "entry": "evidence/tesseract",
                "input_mime": ["image/png", "image/jpeg", "image/webp"],
                "permissions": ["filesystem:case-storage"],
                "cloud": false
            }),
            enabled: true,
            created_at: now.into(),
        },
        PluginManifest {
            id: "plugin.ai.ollama".into(),
            name: "Ollama Provider".into(),
            version: "0.1.0".into(),
            description: "Local chat and embedding provider for retrieval-augmented analysis.".into(),
            capability: "ai-provider".into(),
            risk: "local-service".into(),
            manifest: json!({
                "endpoint": "http://127.0.0.1:11434",
                "models": ["llama3.1", "nomic-embed-text"],
                "permissions": ["localhost:http"]
            }),
            enabled: true,
            created_at: now.into(),
        },
    ]
}
