import { FileArchive, Hash, ScanSearch } from "lucide-react";
import type { Entity, Evidence } from "@signalforge/shared";

export function EvidenceView({ evidence, entities }: { evidence: Evidence[]; entities: Entity[] }) {
  return (
    <div className="evidence-view">
      <div className="pane-title">Evidence Locker</div>
      <div className="evidence-grid">
        {evidence.map((item) => {
          const linked = entities.find((entity) => entity.id === item.entity_id);
          return (
            <article key={item.id} className="evidence-card">
              <FileArchive size={20} />
              <strong>{item.title}</strong>
              <span>{item.evidence_type} {linked ? `/ ${linked.label}` : ""}</span>
              <p>{item.extracted_text}</p>
              <code><Hash size={12} /> {item.hash}</code>
            </article>
          );
        })}
        <article className="evidence-drop">
          <ScanSearch />
          <strong>Ingest Queue</strong>
          <span>PDF, images, JSON, CSV, screenshots, web archives</span>
        </article>
      </div>
    </div>
  );
}
