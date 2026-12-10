"use client";

import { useEffect, useState } from "react";
import { usePathname } from "next/navigation";
import { Button } from "./Button";
import { StateChip } from "./StateChip";
import { links, routes } from "@/lib/content";

type Info = { algo: string; bytes: number[]; closest: string; edits: number; time: string };

const pages: string[] = Object.values(routes);

// Edit distance between two paths, to suggest the page the visitor meant.
function edits(a: string, b: string) {
  let row = Array.from({ length: b.length + 1 }, (_, j) => j);
  for (let i = 1; i <= a.length; i++) {
    const next = [i];
    for (let j = 1; j <= b.length; j++) {
      next[j] = Math.min(row[j] + 1, next[j - 1] + 1, row[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    }
    row = next;
  }
  return row[b.length];
}

async function digest(text: string): Promise<[string, number[]]> {
  const data = new TextEncoder().encode(text);
  if (globalThis.crypto?.subtle) {
    return ["sha-256", [...new Uint8Array(await crypto.subtle.digest("SHA-256", data))]];
  }
  // Plain http on a LAN has no crypto.subtle. FNV-1a, stretched to 32 bytes.
  let h = 0x811c9dc5;
  const out: number[] = [];
  for (let i = 0; i < 32; i++) {
    for (const b of data) h = Math.imul(h ^ b ^ i, 0x01000193) >>> 0;
    out.push(h & 0xff);
  }
  return ["fnv-1a", out];
}

const hex = (bytes: number[]) =>
  bytes.map((b) => b.toString(16).padStart(2, "0")).join("").match(/.{4}/g)!.join(" ");

// The missing address, filed as a Pukaar report: a real hash of the path,
// a real search of the site's pages, and a card that waits for a steward.
export function MissingReport({ children }: { children: React.ReactNode }) {
  const path = usePathname() || "/";
  const [info, setInfo] = useState<Info | null>(null);

  useEffect(() => {
    const key = path.toLowerCase().replace(/\/+$/, "") || "/";
    const [closest, d] = pages
      .map((p) => [p, edits(key, p)] as const)
      .sort((x, y) => x[1] - y[1])[0];
    digest(path).then(([algo, bytes]) =>
      setInfo({
        algo,
        bytes,
        closest,
        edits: d,
        time: new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false }),
      }),
    );
  }, [path]);

  const near = info && info.closest !== "/" && info.edits <= 4 ? info.closest : null;
  const reportUrl = `${links.repo}/issues/new?${new URLSearchParams({
    title: `Broken link: ${path}`,
    body: `The website shows a 404 for ${path}.\n\nI found the link on: `,
  })}`;

  const trace = info
    ? [
        ["path", path],
        [info.algo, hex(info.bytes.slice(0, 8))],
        ["pages", `${pages.length} known · ${pages.join(", ")}`],
        ["match", `none · closest ${info.closest} (${info.edits} edit${info.edits === 1 ? "" : "s"})`],
        ["deleted", "no · nothing was ever written here"],
      ]
    : [];

  // 8 × 8 fingerprint from the first 64 bits. One cell burns orange.
  const hot = info ? info.bytes[8] % 64 : -1;
  const cells = info ? info.bytes.slice(0, 8).flatMap((b) => [...Array(8)].map((_, k) => (b >> (7 - k)) & 1)) : [];

  return (
    <div className="relative grid grid-cols-[minmax(0,1fr)] items-end gap-16 lg:grid-cols-[minmax(0,1fr)_minmax(0,34rem)] lg:gap-12">
      <div>
        {children}
        <div className="load mt-9 flex flex-wrap gap-3" style={{ "--i": 3 } as React.CSSProperties}>
          <Button href="/" solid>
            Back to Pukaar
          </Button>
          {near && <Button href={near}>Did you mean {near}</Button>}
          <Button href={reportUrl}>Report the broken link</Button>
        </div>
      </div>

      <figure
        className="load relative rounded-[18px] border border-line bg-bg-2 p-5 sm:p-7"
        style={{ "--i": 4 } as React.CSSProperties}
      >
        {["left-2 top-2", "right-2 top-2", "bottom-2 left-2", "bottom-2 right-2"].map((pos) => (
          <span key={pos} aria-hidden className={`absolute size-1 rounded-full bg-dim/60 ${pos}`} />
        ))}
        <div className="flex items-center justify-between gap-3">
          <p className="min-w-0 truncate font-mono text-xs text-dim">
            <span className="text-signal">404</span> {path}
          </p>
          <StateChip state="Reported" />
        </div>
        <p className="mt-4 font-serif text-3xl leading-tight">This page is missing.</p>

        <div className="mt-6 grid min-h-28 grid-cols-[minmax(0,1fr)] gap-6 sm:grid-cols-[7rem_minmax(0,1fr)]">
          <div aria-hidden className="grid size-28 grid-cols-8 gap-[3px] self-start">
            {cells.map((on, n) => (
              <span
                key={n}
                className={`cell rounded-[2px] ${n === hot ? "bg-signal" : on ? "bg-ink/85" : "bg-line"}`}
                style={{ "--d": (n % 8) + Math.floor(n / 8) } as React.CSSProperties}
              />
            ))}
          </div>
          <dl className="min-w-0 font-mono text-[11px] leading-6" aria-label="Lookup trace">
            {trace.map(([k, v], n) => (
              <div key={k} className="type flex gap-3" style={{ "--i": n } as React.CSSProperties}>
                <dt className="w-14 shrink-0 text-bronze">{k}</dt>
                <dd className="min-w-0 truncate text-dim">{v}</dd>
              </div>
            ))}
          </dl>
        </div>

        <div className="relative mt-6 border-l border-line pl-5">
          <span aria-hidden className="absolute -left-[4px] top-1.5 size-2 rounded-full bg-signal" />
          <p className="text-sm font-medium">
            Waiting for a steward <span aria-hidden className="cursor" />
          </p>
          <p className="font-mono text-[11px] text-bronze">
            reported by you{info ? ` · ${info.time}` : ""} · nobody can claim a fix for a page that never existed
          </p>
        </div>
      </figure>
    </div>
  );
}
