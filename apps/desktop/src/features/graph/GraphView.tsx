import { useEffect, useMemo, useRef, useState } from "react";
import cytoscape, { Core, ElementDefinition } from "cytoscape";
import { Crosshair, Filter, LocateFixed, Maximize2, Play, RotateCcw } from "lucide-react";
import type { Entity, GraphPayload } from "@signalforge/shared";
import { entityColors } from "../../lib/theme";
import { useWorkspace } from "../layout/store";
import { api } from "../../lib/api";
import { useQueryClient } from "@tanstack/react-query";

export function GraphView({ graph }: { graph: GraphPayload }) {
  const containerRef = useRef<HTMLDivElement>(null);
  const cyRef = useRef<Core | null>(null);
  const selectEntity = useWorkspace((s) => s.selectEntity);
  const query = useWorkspace((s) => s.query.toLowerCase());
  const [layout, setLayout] = useState("cose");
  const queryClient = useQueryClient();

  const elements = useMemo<ElementDefinition[]>(() => {
    const nodes = graph.entities.map((entity) => ({
      data: {
        id: entity.id,
        label: entity.label,
        type: entity.entity_type,
        confidence: entity.confidence,
        color: entityColors[entity.entity_type]
      },
      classes: entity.tags.includes("pivot") ? "pivot" : ""
    }));
    const edges = graph.relationships.map((rel) => ({
      data: {
        id: rel.id,
        source: rel.source_id,
        target: rel.target_id,
        label: rel.label,
        weight: rel.weight
      }
    }));
    return [...nodes, ...edges];
  }, [graph]);

  useEffect(() => {
    if (!containerRef.current) return;
    const cy = cytoscape({
      container: containerRef.current,
      elements,
      wheelSensitivity: 0.18,
      minZoom: 0.2,
      maxZoom: 2.8,
      style: [
        {
          selector: "node",
          style: {
            "background-color": "data(color)",
            "border-color": "#d8fbff",
            "border-width": 1,
            color: "#dffcff",
            label: "data(label)",
            "font-size": 9,
            "text-outline-color": "#061017",
            "text-outline-width": 2,
            width: "mapData(confidence, 0, 1, 28, 58)",
            height: "mapData(confidence, 0, 1, 28, 58)",
            "overlay-color": "data(color)",
            "overlay-opacity": 0.08
          }
        },
        { selector: "node.pivot", style: { "border-width": 3, "border-color": "#19f2b4" } },
        {
          selector: "edge",
          style: {
            width: "mapData(weight, 0, 2, 1, 4)",
            "line-color": "#2a6a7d",
            "target-arrow-color": "#2a6a7d",
            "target-arrow-shape": "triangle",
            "curve-style": "bezier",
            label: "data(label)",
            color: "#86f7ff",
            "font-size": 8,
            "text-rotation": "autorotate",
            "text-background-color": "#071018",
            "text-background-opacity": 0.75
          }
        },
        { selector: ":selected", style: { "border-width": 4, "border-color": "#ffc857", "line-color": "#ffc857" } },
        { selector: ".dim", style: { opacity: 0.16 } }
      ] as unknown as cytoscape.StylesheetStyle[],
      layout: { name: layout, animate: true, animationDuration: 700, fit: true, padding: 56 } as cytoscape.LayoutOptions
    });
    cyRef.current = cy;
    cy.on("tap", "node", (event) => {
      const id = event.target.id();
      selectEntity(graph.entities.find((entity) => entity.id === id));
    });
    cy.on("cxttap", "node", async (event) => {
      const entity = graph.entities.find((item) => item.id === event.target.id());
      if (!entity) return;
      const transform = pickTransform(entity);
      if (transform) {
        await api.runTransform(entity.case_id, entity.id, transform);
        await queryClient.invalidateQueries({ queryKey: ["graph", entity.case_id] });
      }
    });
    return () => cy.destroy();
  }, [elements, graph.entities, layout, queryClient, selectEntity]);

  useEffect(() => {
    const cy = cyRef.current;
    if (!cy) return;
    cy.elements().removeClass("dim");
    if (!query) return;
    cy.nodes().forEach((node) => {
      if (!String(node.data("label")).toLowerCase().includes(query)) {
        node.addClass("dim");
      }
    });
  }, [query]);

  return (
    <div className="graph-shell">
      <div className="graph-toolbar">
        <button onClick={() => cyRef.current?.fit(undefined, 40)} title="Fit graph"><Maximize2 size={15} /></button>
        <button onClick={() => cyRef.current?.layout({ name: layout, animate: true, fit: true } as cytoscape.LayoutOptions).run()} title="Run layout"><RotateCcw size={15} /></button>
        <button onClick={() => setLayout(layout === "cose" ? "circle" : "cose")} title="Switch layout"><LocateFixed size={15} /></button>
        <button title="Filter graph"><Filter size={15} /></button>
        <button title="Run selected transform"><Play size={15} /></button>
        <span><Crosshair size={14} /> right-click node to run transform</span>
      </div>
      <div ref={containerRef} className="graph-canvas" />
      <div className="minimap">
        {graph.entities.slice(0, 18).map((entity) => <i key={entity.id} style={{ background: entityColors[entity.entity_type] }} />)}
      </div>
    </div>
  );
}

function pickTransform(entity: Entity) {
  if (entity.entity_type === "Domain" || entity.entity_type === "Website") return "local.dns.resolve";
  if (entity.entity_type === "Username") return "local.username.pivot";
  if (entity.entity_type === "Email") return "local.email.breach-hints";
  if (entity.entity_type === "IP Address") return "local.infra.cert";
  return undefined;
}
