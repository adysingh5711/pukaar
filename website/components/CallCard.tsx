import { hero } from "@/lib/content";
import { StateChip } from "./StateChip";

// The hero's record: each step lands in turn, the last line keeps waiting.
export function CallCard({ start = 4 }: { start?: number }) {
  const { call } = hero;
  return (
    <div className="load rounded-[18px] border border-line bg-bg/80 p-6 backdrop-blur-md" style={{ "--i": start } as React.CSSProperties}>
      <div className="flex items-center justify-between gap-3">
        <p className="font-mono text-xs text-dim">
          <span className="text-signal">{call.code}</span> {call.place}
        </p>
        <StateChip state="Fix claimed" />
      </div>
      <p className="mt-4 font-serif text-3xl leading-tight">{call.text}</p>
      <ol className="mt-6 border-l border-line">
        {call.log.map((l, n) => (
          <li key={l.when} className="load relative pb-4 pl-5" style={{ "--i": start + 2 + n * 2 } as React.CSSProperties}>
            <span aria-hidden className="absolute -left-[3px] top-1.5 size-1.5 rounded-full bg-dim" />
            <p className="text-sm">
              <span className="font-medium">{l.who}</span> <span className="text-dim">{l.what}</span>
            </p>
            <p className="font-mono text-[11px] text-bronze">{l.when}</p>
          </li>
        ))}
        <li className="load relative pl-5" style={{ "--i": start + 2 + call.log.length * 2 } as React.CSSProperties}>
          <span aria-hidden className="absolute -left-[4px] top-1.5 size-2 rounded-full bg-signal" />
          <p className="text-sm font-medium">
            {call.waiting} <span aria-hidden className="cursor" />
          </p>
          <p className="font-mono text-[11px] text-bronze">open · nothing deleted</p>
        </li>
      </ol>
    </div>
  );
}
