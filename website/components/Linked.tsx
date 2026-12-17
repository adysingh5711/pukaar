// Plain copy with background links on a few concept terms. Pukaar has no Knowledge Graph entry,
// so the concepts it builds on point to Wikipedia. The visible text does not change, so it still
// matches the FAQ JSON-LD. Each term links once per text.
const terms: [RegExp, string][] = [
  [/end-to-end encrypt(?:ed|ion)/i, "https://en.wikipedia.org/wiki/End-to-end_encryption"],
  [/peer-to-peer/i, "https://en.wikipedia.org/wiki/Peer-to-peer"],
];

export function Linked({ text }: { text: string }) {
  let parts: (string | React.ReactElement)[] = [text];
  for (const [re, href] of terms) {
    parts = parts.flatMap((p) => {
      if (typeof p !== "string") return [p];
      const m = re.exec(p);
      if (!m) return [p];
      return [
        p.slice(0, m.index),
        <a key={href} href={href} rel="noopener" className="underline decoration-line underline-offset-4 transition-colors hover:text-signal">
          {m[0]}
        </a>,
        p.slice(m.index + m[0].length),
      ];
    });
  }
  return <>{parts}</>;
}
