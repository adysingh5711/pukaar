import Image from "next/image";
import Link from "next/link";
import { footer, links, site } from "@/lib/content";
import { GithubIcon, StarIcon } from "./GithubIcon";
import { Button } from "./Button";

// Hourly server fetch. Offline, rate limited or malformed: no count, no error.
async function stars() {
  try {
    const r = await fetch("https://api.github.com/repos/adysingh5711/pukaar", {
      next: { revalidate: 3600 },
      headers: { Accept: "application/vnd.github+json" },
      signal: AbortSignal.timeout(4000),
    });
    if (!r.ok) return null;
    const n = (await r.json()).stargazers_count;
    return typeof n === "number" ? new Intl.NumberFormat("en", { notation: "compact" }).format(n) : null;
  } catch {
    return null;
  }
}

const legal = [
  { href: "/privacy", label: "Privacy" },
  { href: "/terms", label: "Terms" },
  { href: "/security", label: "Security" },
];

export async function Footer() {
  const count = await stars();
  return (
    <footer className="border-t border-line">
      <div className="mx-auto grid max-w-7xl items-end gap-10 px-5 py-16 sm:px-8 lg:grid-cols-[auto_1fr]">
        <p className="flex items-end gap-4 font-serif text-[clamp(4rem,14vw,11rem)] leading-[0.8] tracking-[-0.03em]">
          <Image src="/brand/pukaar-logo-color.svg" width={60} height={97} alt="" unoptimized className="mb-[0.08em] h-[0.72em] w-auto" />
          {site.name}
        </p>
        <div className="flex flex-col gap-6 lg:items-end">
          <div className="flex flex-wrap gap-3 lg:justify-end">
            <Button href={links.repo} label={count ? `Star on GitHub, ${count} stars` : "Star on GitHub"}>
              <GithubIcon />
              <StarIcon />
              Star
              {count && <span className="border-l border-current/30 pl-2">{count}</span>}
            </Button>
            {footer.links.filter((l) => l.label !== "GitHub" && l.label !== "Security").map((l) => (
              <Button key={l.href} href={l.href}>
                {l.label}
              </Button>
            ))}
          </div>
          <nav aria-label="Legal" className="flex gap-5 font-mono text-xs text-dim">
            {legal.map((l) => (
              <Link key={l.href} href={l.href} className="rounded-sm underline-offset-4 transition-colors hover:text-ink hover:underline">
                {l.label}
              </Link>
            ))}
          </nav>
          <p className="max-w-md font-mono text-xs leading-relaxed text-bronze lg:text-right">{footer.line}</p>
        </div>
      </div>
    </footer>
  );
}
