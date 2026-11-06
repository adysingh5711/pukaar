import Image from "next/image";
import Link from "next/link";
import { links, nav } from "@/lib/content";
import { Button } from "./Button";

// Fixed three-column bar: mark, pill nav, GitHub. A scroll line runs on top.
export function Header() {
  return (
    <header className="fixed inset-x-0 top-0 z-50 border-b border-line bg-bg/70 backdrop-blur-md">
      <div aria-hidden className="progress absolute inset-x-0 top-0 h-px bg-signal" />
      <div className="mx-auto grid max-w-7xl grid-cols-[1fr_auto] items-center gap-4 px-5 py-3 sm:px-8 md:grid-cols-[1fr_auto_1fr]">
        <Link href="/" className="flex items-center gap-2.5 justify-self-start rounded-md">
          <Image src="/brand/pukaar-logo-color.svg" width={18} height={29} alt="" unoptimized />
          <span className="font-serif text-2xl leading-none">Pukaar</span>
        </Link>
        <nav aria-label="Sections" className="hidden rounded-full border border-line md:flex">
          {nav.map((n, i) => (
            <a
              key={n.href}
              href={`/${n.href}`}
              className={`label px-4 py-2 text-dim transition-colors hover:text-ink ${i ? "border-l border-line" : ""}`}
            >
              {n.label}
            </a>
          ))}
        </nav>
        <Button href={links.repo} className="justify-self-end !py-2">
          GitHub
        </Button>
      </div>
    </header>
  );
}
