import { Fingerprint, GitFork, Tags } from "lucide-react";
import type { GraphPayload } from "@signalforge/shared";
import { useWorkspace } from "../layout/store";
import { entityColors } from "../../lib/theme";

export function Inspector({ graph }: { graph: GraphPayload }) {
  const selected = useWorkspace((s) => s.selectedEntity) ?? graph.entities[0];
  const links = graph.relationships.filter((rel) => rel.source_id === selected.id || rel.target_id === selected.id);
  return (
    <section className="panel inspector">
      <div className="pane-title">Entity Inspector</div>
      <div className="entity-head">
        <i style={{ background: entityColors[selected.entity_type] }} />
        <div>
          <strong>{selected.label}</strong>
          <span>{selected.entity_type}</span>
        </div>
      </div>
      <div className="confidence"><b style={{ width: `${selected.confidence * 100}%` }} /></div>
      <dl>
        <dt><Fingerprint size={13} /> Value</dt><dd>{selected.value}</dd>
        <dt><Tags size={13} /> Tags</dt><dd>{selected.tags.join(" / ") || "none"}</dd>
        <dt><GitFork size={13} /> Relationships</dt><dd>{links.length}</dd>
      </dl>
      <p>{selected.notes}</p>
    </section>
  );
}
