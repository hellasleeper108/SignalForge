import type { GraphPayload } from "@signalforge/shared";

export function TimelineView({ graph }: { graph: GraphPayload }) {
  const events = graph.entities
    .filter((entity) => entity.entity_type === "Event" || entity.tags.includes("timeline"))
    .map((entity, index) => ({ entity, left: 8 + index * 24 }));

  return (
    <div className="timeline-view">
      <div className="pane-title">Chronology</div>
      <div className="timeline-band">
        {events.map(({ entity, left }) => (
          <button key={entity.id} className="timeline-event" style={{ left: `${left}%` }}>
            <span>{new Date(entity.value).toLocaleDateString(undefined, { month: "short", day: "numeric" })}</span>
            <strong>{entity.label}</strong>
          </button>
        ))}
      </div>
      <div className="timeline-grid">
        {graph.relationships.slice(0, 6).map((rel) => (
          <div key={rel.id}>
            <b>{rel.label}</b>
            <span>{rel.source} / confidence {Math.round(rel.confidence * 100)}%</span>
          </div>
        ))}
      </div>
    </div>
  );
}
