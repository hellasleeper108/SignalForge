import { useEffect } from "react";
import { useQuery } from "@tanstack/react-query";
import { AnimatePresence, motion } from "framer-motion";
import { Activity, BrainCircuit, Clock3, Database, FolderKanban, Map, Network, Search, Shield, TerminalSquare } from "lucide-react";
import { api } from "./lib/api";
import { useWorkspace } from "./features/layout/store";
import { CommandPalette } from "./features/command/CommandPalette";
import { CaseRail } from "./features/cases/CaseRail";
import { GraphView } from "./features/graph/GraphView";
import { Inspector } from "./features/entities/Inspector";
import { TimelineView } from "./features/timeline/TimelineView";
import { MapView } from "./features/map/MapView";
import { EvidenceView } from "./features/evidence/EvidenceView";
import { IntelligenceFeed } from "./features/transforms/IntelligenceFeed";
import { AiPanel } from "./features/ai/AiPanel";

const views = [
  { id: "graph", label: "Graph", icon: Network },
  { id: "timeline", label: "Timeline", icon: Clock3 },
  { id: "map", label: "Map", icon: Map },
  { id: "evidence", label: "Evidence", icon: Database },
  { id: "notebook", label: "Notebook", icon: TerminalSquare }
] as const;

export function App() {
  const { activeCaseId, setActiveCaseId, activeView, setActiveView, setCommandOpen, query, setQuery } = useWorkspace();
  const cases = useQuery({ queryKey: ["cases"], queryFn: api.listCases });

  useEffect(() => {
    if (!activeCaseId && cases.data?.[0]) setActiveCaseId(cases.data[0].id);
  }, [activeCaseId, cases.data, setActiveCaseId]);

  const graph = useQuery({
    queryKey: ["graph", activeCaseId],
    queryFn: () => api.getCaseGraph(activeCaseId!),
    enabled: Boolean(activeCaseId)
  });
  const feed = useQuery({
    queryKey: ["feed", activeCaseId],
    queryFn: () => api.listFeedEvents(activeCaseId!),
    enabled: Boolean(activeCaseId)
  });
  const timeline = useQuery({
    queryKey: ["timeline", activeCaseId],
    queryFn: () => api.listTimelineEvents(activeCaseId!),
    enabled: Boolean(activeCaseId)
  });
  const plugins = useQuery({
    queryKey: ["plugins"],
    queryFn: api.listPlugins
  });

  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setCommandOpen(true);
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [setCommandOpen]);

  const data = graph.data;

  return (
    <div className="app-shell">
      <div className="scanlines" />
      <header className="topbar">
        <div className="brand">
          <div className="mark">SF</div>
          <div>
            <strong>SignalForge</strong>
            <span>local intelligence workstation</span>
          </div>
        </div>
        <div className="global-search">
          <Search size={15} />
          <input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search entities, evidence, notes" />
          <kbd>⌘K</kbd>
        </div>
        <div className="status-strip">
          <span><Shield size={14} /> offline-ready</span>
          <span><Activity size={14} /> {data?.entities.length ?? 0} nodes</span>
          <span><BrainCircuit size={14} /> ollama local</span>
        </div>
      </header>

      <main className="workspace-grid">
        <aside className="left-rail">
          <CaseRail cases={cases.data ?? []} activeCaseId={activeCaseId} />
        </aside>

        <section className="center-stack">
          <nav className="view-tabs">
            {views.map((view) => {
              const Icon = view.icon;
              return (
                <button key={view.id} className={activeView === view.id ? "active" : ""} onClick={() => setActiveView(view.id)}>
                  <Icon size={16} />
                  {view.label}
                </button>
              );
            })}
          </nav>

          <AnimatePresence mode="wait">
            <motion.div
              key={activeView}
              className="view-stage"
              initial={{ opacity: 0, y: 12 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -10 }}
              transition={{ duration: 0.18 }}
            >
              {!data && <div className="loading-grid"><FolderKanban /> Loading investigation matrix</div>}
              {data && activeView === "graph" && <GraphView graph={data} />}
              {data && activeView === "timeline" && <TimelineView graph={data} events={timeline.data ?? []} />}
              {data && activeView === "map" && <MapView graph={data} />}
              {data && activeView === "evidence" && <EvidenceView caseId={data.case_data.id} evidence={data.evidence} entities={data.entities} />}
              {data && activeView === "notebook" && <Notebook title={data.case_data.title} />}
            </motion.div>
          </AnimatePresence>
        </section>

        <aside className="right-rail">
          {data && <Inspector graph={data} />}
          {data && <IntelligenceFeed graph={data} events={feed.data ?? []} plugins={plugins.data ?? []} />}
          {data && <AiPanel caseId={data.case_data.id} />}
        </aside>
      </main>
      <CommandPalette graph={data} />
    </div>
  );
}

function Notebook({ title }: { title: string }) {
  return (
    <div className="notebook">
      <div className="pane-title">Notebook / {title}</div>
      <textarea
        defaultValue={`# Working theory\n\n- Alias reuse links nightforge to blackquay.dev.\n- Infrastructure pivots need DNS, certificate, and archive verification.\n- Funding wallet requires source attribution before escalation.\n\n## Next pivots\n\nRun username and DNS transforms, then compare event timings against evidence capture windows.`}
      />
    </div>
  );
}
