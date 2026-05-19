import { useMutation } from "@tanstack/react-query";
import { BrainCircuit, Sparkles } from "lucide-react";
import { api } from "../../lib/api";

export function AiPanel({ caseId }: { caseId: string }) {
  const summary = useMutation({ mutationFn: () => api.aiSummarize(caseId) });
  return (
    <section className="panel ai-panel">
      <div className="pane-title"><BrainCircuit size={14} /> AI Investigator</div>
      <button onClick={() => summary.mutate()}><Sparkles size={14} /> Generate local summary</button>
      <p>{summary.data ?? "Ollama-ready analysis panel. Retrieval hooks are designed for local embeddings and case evidence context."}</p>
    </section>
  );
}
