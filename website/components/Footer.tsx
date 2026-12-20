import Image from "next/image";
import Link from "next/link";
import { footer, links, site } from "@/lib/content";
import { lastModified } from "@/lib/seo";
import { GithubIcon, StarIcon } from "./GithubIcon";
import { Button } from "./Button";

// The same date as dateModified in the JSON-LD, so the visible date and the structured data agree.
const updated = new Date(lastModified).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });

const legal = [
  { href: "/about", label: "About" },
  { href: "/contact", label: "Contact" },
  { href: "/privacy", label: "Privacy" },
  { href: "/terms", label: "Terms" },
  { href: "/security", label: "Security" },
];

export function Footer() {
  return (
    <footer className="border-t border-line">
      <div className="mx-auto grid max-w-7xl items-end gap-10 px-5 py-16 sm:px-8 lg:grid-cols-[auto_1fr]">
        <p className="flex items-end gap-4 font-serif text-[clamp(4rem,14vw,11rem)] leading-[0.8] tracking-[-0.03em]">
          <Image src="/brand/pukaar-logo-color.svg" width={60} height={97} alt="Pukaar logo" unoptimized className="mb-[0.08em] h-[0.72em] w-auto" />
          {site.name}
        </p>
        <div className="flex flex-col gap-6 lg:items-end">
          <div className="flex flex-wrap gap-3 lg:justify-end">
            <Button href={links.repo} label="Star on GitHub" newTab>
              <GithubIcon />
              <StarIcon />
              Star
            </Button>
            {footer.links.filter((l) => l.label !== "GitHub" && l.label !== "Security").map((l) => (
              <Button key={l.href} href={l.href}>
                {l.label}
              </Button>
            ))}
          </div>
          <nav aria-label="Legal" className="flex flex-wrap gap-x-5 gap-y-2 font-mono text-xs text-dim">
            {legal.map((l) => (
              <Link key={l.href} href={l.href} className="rounded-sm underline-offset-4 transition-colors hover:text-ink hover:underline">
                {l.label}
              </Link>
            ))}
          </nav>
          <p className="max-w-md font-mono text-xs leading-relaxed text-bronze lg:text-right">{footer.line}</p>
          <p className="font-mono text-xs text-dim">Page updated <time dateTime={lastModified}>{updated}</time></p>
        </div>
      </div>
    </footer>
  );
}
