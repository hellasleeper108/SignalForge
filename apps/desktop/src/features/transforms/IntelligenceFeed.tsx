import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Boxes, Radio, Zap } from "lucide-react";
import type { FeedEvent, GraphPayload, PluginManifest, TransformProgress } from "@signalforge/shared";

export function IntelligenceFeed({ graph, events, plugins }: { graph: GraphPayload; events: FeedEvent[]; plugins: PluginManifest[] }) {
  const [liveEvents, setLiveEvents] = useState<TransformProgress[]>([]);

  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    const unlisten = listen<TransformProgress>("transform-progress", (event) => {
      setLiveEvents((current) => [event.payload, ...current].slice(0, 8));
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  const fallback = graph.relationships.slice(-3).map((rel) => ({
    run_id: rel.id,
    transform_id: rel.source,
    entity_id: rel.source_id,
    status: "completed",
    progress: rel.confidence,
    message: rel.label,
    severity: "info"
  })) as TransformProgress[];

  return (
    <section className="panel feed">
      <div className="pane-title"><Radio size={14} /> Intelligence Feed</div>
      {(liveEvents.length ? liveEvents : fallback).map((item) => (
        <div key={`${item.run_id}-${item.message}`} className="feed-row">
          <Zap size={13} />
          <div>
            <strong>{item.transform_id} / {item.severity}</strong>
            <span>{item.message}</span>
            <i style={{ width: `${item.progress * 100}%` }} />
          </div>
        </div>
      ))}
      {events.slice(0, 5).map((event) => (
        <div key={event.id} className="feed-row persisted">
          <Zap size={13} />
          <div>
            <strong>{event.source} / {event.severity}</strong>
            <span>{event.title}: {event.message}</span>
            <i style={{ width: "100%" }} />
          </div>
        </div>
      ))}
      <div className="plugin-strip">
        <Boxes size={13} />
        <span>{plugins.length} plugins registered</span>
      </div>
    </section>
  );
}
