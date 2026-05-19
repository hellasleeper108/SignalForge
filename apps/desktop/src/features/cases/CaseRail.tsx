import { Plus, RadioTower } from "lucide-react";
import type { InvestigationCase } from "@signalforge/shared";
import { useWorkspace } from "../layout/store";

export function CaseRail({ cases, activeCaseId }: { cases: InvestigationCase[]; activeCaseId?: string }) {
  const setActiveCaseId = useWorkspace((s) => s.setActiveCaseId);
  return (
    <div className="case-rail">
      <div className="rail-heading">
        <span>Cases</span>
        <button title="Create case"><Plus size={15} /></button>
      </div>
      {cases.map((item) => (
        <button key={item.id} className={`case-card ${activeCaseId === item.id ? "active" : ""}`} onClick={() => setActiveCaseId(item.id)}>
          <div className="case-priority">{item.priority}</div>
          <strong>{item.title}</strong>
          <p>{item.summary}</p>
          <span><RadioTower size={13} /> {item.status}</span>
        </button>
      ))}
      <div className="module-list">
        <b>Adapters</b>
        <span>SpiderFoot</span>
        <span>theHarvester</span>
        <span>Sherlock</span>
        <span>Holehe</span>
        <span>Amass</span>
        <span>Shodan / Censys</span>
      </div>
    </div>
  );
}
