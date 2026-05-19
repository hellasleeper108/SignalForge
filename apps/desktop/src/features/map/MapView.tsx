import { useEffect, useRef } from "react";
import maplibregl from "maplibre-gl";
import type { GraphPayload } from "@signalforge/shared";

export function MapView({ graph }: { graph: GraphPayload }) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!ref.current) return;
    const map = new maplibregl.Map({
      container: ref.current,
      style: {
        version: 8,
        sources: {
          osm: {
            type: "raster",
            tiles: ["https://tile.openstreetmap.org/{z}/{x}/{y}.png"],
            tileSize: 256,
            attribution: "OpenStreetMap"
          }
        },
        layers: [{ id: "osm", type: "raster", source: "osm", paint: { "raster-saturation": -0.8, "raster-contrast": 0.35 } }]
      },
      center: [-21.9426, 64.1466],
      zoom: 2.3,
      interactive: true
    });
    graph.entities.filter((entity) => entity.entity_type === "Location").forEach((entity) => {
      const [lat, lng] = entity.value.split(",").map(Number);
      if (Number.isFinite(lat) && Number.isFinite(lng)) {
        new maplibregl.Marker({ color: "#19f2b4" }).setLngLat([lng, lat]).setPopup(new maplibregl.Popup().setText(entity.label)).addTo(map);
      }
    });
    return () => map.remove();
  }, [graph.entities]);

  return (
    <div className="map-view">
      <div className="pane-title">Geospatial Intelligence</div>
      <div ref={ref} className="map-canvas" />
    </div>
  );
}
