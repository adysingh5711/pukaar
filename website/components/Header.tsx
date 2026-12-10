import Image from "next/image";
import Link from "next/link";
import { links, nav, site } from "@/lib/content";
import { Button } from "./Button";

// Fixed three-column bar: mark and liner, pill nav, GitHub. A scroll line runs on top.
export function Header() {
  return (
    <header className="fixed inset-x-0 top-0 z-50 border-b border-line bg-bg/70 backdrop-blur-md">
      <div aria-hidden className="progress absolute inset-x-0 top-0 h-px bg-signal" />
      <div className="mx-auto grid max-w-7xl grid-cols-[1fr_auto] items-center gap-4 px-5 py-3 sm:px-8 md:grid-cols-[1fr_auto_1fr]">
        <Link href="/" className="-my-2 flex items-center gap-2.5 justify-self-start rounded-md py-2">
          <Image src="/brand/pukaar-logo-color.svg" width={18} height={29} alt="" unoptimized />
          <span className="font-serif text-2xl leading-none">{site.name}</span>
          <span className="hidden max-w-[12rem] border-l border-line pl-3 text-xs leading-snug text-dim lg:block">{site.liner}</span>
        </Link>
        <nav aria-label="Sections" className="hidden rounded-full border border-line md:flex">
          {nav.map((n, i) => (
            <Link
              key={n.href}
              href={n.href}
              className={`label px-3 py-2 text-dim transition-colors hover:text-ink xl:px-4 ${i ? "border-l border-line" : ""}`}
            >
              {n.label}
            </Link>
          ))}
        </nav>
        <Button href={links.repo} className="justify-self-end !py-2 max-md:-my-1 md:!min-h-0">
          GitHub
        </Button>
      </div>
    </header>
  );
}
