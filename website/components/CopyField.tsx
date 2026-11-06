"use client";

import { useState } from "react";

// A read-only value with a copy button, for the Basecamp source URL.
export function CopyField({ value }: { value: string }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(value);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard blocked: the text is selectable, so the user can copy by hand.
    }
  };
  return (
    <div className="flex items-stretch overflow-hidden rounded-xl border border-line bg-bg-2">
      <code className="min-w-0 flex-1 overflow-x-auto px-4 py-3 font-mono text-xs leading-relaxed whitespace-nowrap select-all">{value}</code>
      <button type="button" onClick={copy} className="label shrink-0 border-l border-line px-4 transition-colors hover:bg-signal hover:text-bg">
        <span aria-live="polite">{copied ? "Copied" : "Copy"}</span>
      </button>
    </div>
  );
}
