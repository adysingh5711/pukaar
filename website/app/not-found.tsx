import { Button } from "@/components/Button";

export default function NotFound() {
  return (
    <section className="mx-auto flex min-h-[80dvh] max-w-7xl flex-col justify-end px-5 pt-32 pb-20 sm:px-8">
      <p className="load font-mono text-xs text-bronze">404 · no such page</p>
      <h1 className="load mt-5 max-w-4xl font-serif text-[clamp(3rem,8vw,7rem)] leading-[0.92] tracking-[-0.025em]" style={{ "--i": 1 } as React.CSSProperties}>
        Nothing here, and nothing was{" "}
        <span className="whitespace-nowrap">
          deleted.<span aria-hidden className="cursor ml-2" />
        </span>
      </h1>
      <p className="load mt-6 max-w-xl text-lg text-dim" style={{ "--i": 2 } as React.CSSProperties}>
        This page never existed. The address may have a typo.
      </p>
      <div className="load mt-9" style={{ "--i": 3 } as React.CSSProperties}>
        <Button href="/" solid>
          Back to Pukaar
        </Button>
      </div>
    </section>
  );
}
