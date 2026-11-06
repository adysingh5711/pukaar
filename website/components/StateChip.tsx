// Issue state as the app labels it, coloured by how close it is to closed.
const tone: Record<string, string> = {
  Reported: "text-amber border-amber/40",
  "In progress": "text-dim border-line",
  "Fix claimed": "text-signal border-signal/50",
  Resolved: "text-ok border-ok/40",
};

export function StateChip({ state }: { state: string }) {
  return (
    <span className={`label shrink-0 rounded-full border px-3 py-1 text-[10px] ${tone[state] ?? "text-dim border-line"}`}>
      {state}
    </span>
  );
}
