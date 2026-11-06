import { reports } from "@/lib/content";
import { StateChip } from "./StateChip";

// Sample Dhun Camp reports sliding past. The second copy is decorative.
export function Marquee() {
  const row = (hidden: boolean) =>
    reports.map((r, n) => (
      <li key={`${hidden}-${n}`} aria-hidden={hidden || undefined} className="flex shrink-0 items-center gap-4 px-8">
        <span className="font-mono text-sm text-signal">{r.code}</span>
        <span className="font-serif text-3xl whitespace-nowrap sm:text-4xl">{r.text}</span>
        <StateChip state={r.state} />
        <span aria-hidden className="ml-4 text-dim">/</span>
      </li>
    ));
  return (
    <div className="marquee overflow-hidden border-y border-line py-7" aria-label="Sample reports from Dhun Camp">
      <ul className="marquee-track flex w-max">
        {row(false)}
        {row(true)}
      </ul>
    </div>
  );
}
