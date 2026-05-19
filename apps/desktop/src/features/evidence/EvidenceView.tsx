import { useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { FileArchive, Hash, ScanSearch, UploadCloud } from "lucide-react";
import type { Entity, Evidence } from "@signalforge/shared";
import { api } from "../../lib/api";

export function EvidenceView({ caseId, evidence, entities }: { caseId: string; evidence: Evidence[]; entities: Entity[] }) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [status, setStatus] = useState("Drop files or click ingest");
  const queryClient = useQueryClient();

  async function ingest(files: FileList | null) {
    if (!files?.length) return;
    setStatus(`Ingesting ${files.length} artifact${files.length > 1 ? "s" : ""}`);
    for (const file of Array.from(files)) {
      const bytes = new Uint8Array(await file.arrayBuffer());
      let binary = "";
      bytes.forEach((byte) => { binary += String.fromCharCode(byte); });
      await api.ingestEvidence({
        case_id: caseId,
        filename: file.name,
        mime_type: file.type || "application/octet-stream",
        content_base64: btoa(binary),
        source: "ui-dropzone"
      });
    }
    await queryClient.invalidateQueries({ queryKey: ["graph", caseId] });
    await queryClient.invalidateQueries({ queryKey: ["feed", caseId] });
    await queryClient.invalidateQueries({ queryKey: ["timeline", caseId] });
    setStatus("Evidence indexed locally");
  }

  return (
    <div className="evidence-view">
      <div className="pane-title">Evidence Locker</div>
      <button
        className="evidence-ingest"
        onClick={() => inputRef.current?.click()}
        onDragOver={(event) => event.preventDefault()}
        onDrop={(event) => {
          event.preventDefault();
          void ingest(event.dataTransfer.files);
        }}
      >
        <UploadCloud size={18} />
        <strong>Ingest Evidence</strong>
        <span>{status}</span>
      </button>
      <input ref={inputRef} type="file" multiple hidden onChange={(event) => void ingest(event.currentTarget.files)} />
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
