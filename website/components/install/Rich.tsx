// Renders **label** marks from lib/install.ts as <strong> and `code` marks as <code>.
export function Rich({ text }: { text: string }) {
  return text.split(/(\*\*[^*]+\*\*|`[^`]+`)/).map((part, i) =>
    part.startsWith("**") ? (
      <strong key={i} className="font-semibold text-ink">{part.slice(2, -2)}</strong>
    ) : part.startsWith("`") ? (
      <code key={i} className="font-mono text-[0.9em] break-words text-ink">{part.slice(1, -1)}</code>
    ) : (
      part
    ),
  );
}
