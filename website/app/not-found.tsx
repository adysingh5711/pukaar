import { MissingReport } from "@/components/MissingReport";

export default function NotFound() {
  return (
    <section className="relative mx-auto flex min-h-[88dvh] max-w-7xl flex-col justify-end overflow-hidden px-5 pt-32 pb-20 sm:px-8">
      <span
        aria-hidden
        className="pointer-events-none absolute top-16 left-0 select-none font-serif text-[clamp(12rem,34vw,30rem)] leading-none tracking-[-0.04em] text-ink/[0.045]"
      >
        404
      </span>
      <MissingReport>
        <h1 className="load relative max-w-2xl font-serif text-[clamp(3rem,7vw,6rem)] leading-[0.95] tracking-[-0.025em]" style={{ "--i": 1 } as React.CSSProperties}>
          Nobody ever signed this page.
        </h1>
        <p className="load relative mt-6 max-w-lg text-lg text-dim" style={{ "--i": 2 } as React.CSSProperties}>
          No page on this site has this address. Nothing was deleted, because nothing was ever written here. Check the address for a typo, or tell us where the link came from.
        </p>
      </MissingReport>
    </section>
  );
}
