import type { GraphPayload, TimelineEvent } from "@signalforge/shared";

export function TimelineView({ graph, events }: { graph: GraphPayload; events: TimelineEvent[] }) {
  const entityEvents = graph.entities
    .filter((entity) => entity.entity_type === "Event" || entity.tags.includes("timeline"))
    .map((entity, index) => ({ entity, left: 8 + index * 24 }));
  const timeline = events.length ? events : entityEvents.map(({ entity }) => ({
    id: entity.id,
    case_id: entity.case_id,
    entity_id: entity.id,
    evidence_id: null,
    timestamp: entity.value,
    event_type: "entity",
    title: entity.label,
    description: entity.notes,
    confidence: entity.confidence,
    source: entity.source,
    metadata: entity.metadata
  }));

  return (
    <div className="timeline-view">
      <div className="pane-title">Chronology</div>
      <div className="timeline-band">
        {timeline.map((event, index) => (
          <button key={event.id} className="timeline-event" style={{ left: `${8 + (index % 5) * 18}%` }}>
            <span>{new Date(event.timestamp).toLocaleDateString(undefined, { month: "short", day: "numeric" })}</span>
            <strong>{event.title}</strong>
          </button>
        ))}
      </div>
      <div className="timeline-grid">
        {timeline.slice(0, 6).map((event) => (
          <div key={event.id}>
            <b>{event.title}</b>
            <span>{event.source} / confidence {Math.round(event.confidence * 100)}%</span>
          </div>
        ))}
      </div>
    </div>
  );
}
