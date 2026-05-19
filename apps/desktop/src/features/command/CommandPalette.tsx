import { motion } from "framer-motion";
import { Command, Network, Search, Zap } from "lucide-react";
import type { GraphPayload } from "@signalforge/shared";
import { useWorkspace } from "../layout/store";

export function CommandPalette({ graph }: { graph?: GraphPayload }) {
  const open = useWorkspace((s) => s.commandOpen);
  const setOpen = useWorkspace((s) => s.setCommandOpen);
  const setView = useWorkspace((s) => s.setActiveView);
  if (!open) return null;

  return (
    <div className="command-scrim" onMouseDown={() => setOpen(false)}>
      <motion.div className="command-palette" onMouseDown={(event) => event.stopPropagation()} initial={{ opacity: 0, y: -20 }} animate={{ opacity: 1, y: 0 }}>
        <label><Command size={17} /><input autoFocus placeholder="Run command, search graph, launch transform" /></label>
        <button onClick={() => { setView("graph"); setOpen(false); }}><Network size={15} /> Focus graph canvas</button>
        <button onClick={() => { setView("evidence"); setOpen(false); }}><Search size={15} /> Search evidence locker</button>
        <button><Zap size={15} /> Run transforms on selected node</button>
        <span>{graph ? `${graph.entities.length} entities indexed locally` : "No active case"}</span>
      </motion.div>
    </div>
  );
}
