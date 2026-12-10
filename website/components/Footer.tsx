import Image from "next/image";
import { footer, site } from "@/lib/content";
import { Button } from "./Button";

export function Footer() {
  return (
    <footer className="border-t border-line">
      <div className="mx-auto grid max-w-7xl items-end gap-10 px-5 py-16 sm:px-8 lg:grid-cols-[auto_1fr]">
        <p className="flex items-end gap-4 font-serif text-[clamp(4rem,14vw,11rem)] leading-[0.8] tracking-[-0.03em]">
          <Image src="/brand/pukaar-logo-color.svg" width={60} height={97} alt="" unoptimized className="mb-[0.08em] h-[0.72em] w-auto" />
          {site.name}
        </p>
        <div className="flex flex-col gap-6 lg:items-end">
          <div className="flex flex-wrap gap-3 lg:justify-end">
            {footer.links.map((l) => (
              <Button key={l.href} href={l.href}>
                {l.label}
              </Button>
            ))}
          </div>
          <p className="max-w-md font-mono text-xs leading-relaxed text-bronze lg:text-right">{footer.line}</p>
        </div>
      </div>
    </footer>
  );
}
