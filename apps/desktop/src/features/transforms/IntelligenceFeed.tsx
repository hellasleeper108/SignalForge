import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Radio, Zap } from "lucide-react";
import type { GraphPayload, TransformProgress } from "@signalforge/shared";

export function IntelligenceFeed({ graph }: { graph: GraphPayload }) {
  const [events, setEvents] = useState<TransformProgress[]>([]);

  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    const unlisten = listen<TransformProgress>("transform-progress", (event) => {
      setEvents((current) => [event.payload, ...current].slice(0, 12));
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  const fallback = graph.relationships.slice(-4).map((rel) => ({
    run_id: rel.id,
    transform_id: rel.source,
    entity_id: rel.source_id,
    status: "completed",
    progress: rel.confidence,
    message: rel.label
  })) as TransformProgress[];

  const feed = events.length ? events : fallback;

  return (
    <section className="panel feed">
      <div className="pane-title"><Radio size={14} /> Intelligence Feed</div>
      {feed.map((item) => (
        <div key={`${item.run_id}-${item.message}`} className="feed-row">
          <Zap size={13} />
          <div>
            <strong>{item.transform_id}</strong>
            <span>{item.message}</span>
            <i style={{ width: `${item.progress * 100}%` }} />
          </div>
        </div>
      ))}
    </section>
  );
}
