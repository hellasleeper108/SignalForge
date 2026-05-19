import { useMutation } from "@tanstack/react-query";
import { BrainCircuit, Download, Sparkles } from "lucide-react";
import { api } from "../../lib/api";

export function AiPanel({ caseId }: { caseId: string }) {
  const summary = useMutation({ mutationFn: () => api.aiSummarize(caseId) });
  const report = useMutation({ mutationFn: () => api.exportCase({ case_id: caseId, format: "markdown" }) });
  return (
    <section className="panel ai-panel">
      <div className="pane-title"><BrainCircuit size={14} /> AI Investigator</div>
      <button onClick={() => summary.mutate()}><Sparkles size={14} /> Generate local summary</button>
      <button onClick={() => report.mutate()}><Download size={14} /> Build markdown report</button>
      <p>{summary.data?.summary ?? "Ollama-ready analysis panel. Retrieval hooks are designed for local embeddings and case evidence context."}</p>
      {summary.data && (
        <div className="ai-detail">
          <span>confidence {Math.round(summary.data.confidence * 100)}%</span>
          {summary.data.hypotheses.slice(0, 2).map((item) => <b key={item}>{item}</b>)}
        </div>
      )}
      {report.data && <code>{report.data.filename}</code>}
    </section>
  );
}
