import { Reveal } from "./Reveal";

type Props = {
  id?: string;
  label?: string;
  title?: string;
  lede?: string;
  children?: React.ReactNode;
  className?: string;
};

// Page block: a lowercase mono label in the left gutter, serif title, lede.
export function Section({ id, label, title, lede, children, className = "" }: Props) {
  return (
    <section id={id} className={`mx-auto max-w-7xl px-5 py-24 sm:px-8 md:py-36 ${className}`}>
      {title && (
        <div className="grid gap-6 md:grid-cols-12">
          <Reveal className="md:col-span-3">
            {label && <p className="font-mono text-xs text-bronze">{label}</p>}
          </Reveal>
          <div className="md:col-span-9">
            <Reveal i={1}>
              <h2 className="font-serif text-5xl leading-[0.95] tracking-[-0.02em] text-balance sm:text-6xl lg:text-7xl">{title}</h2>
            </Reveal>
            {lede && (
              <Reveal i={2}>
                <p className="mt-6 max-w-2xl text-lg leading-relaxed text-dim">{lede}</p>
              </Reveal>
            )}
          </div>
        </div>
      )}
      {children}
    </section>
  );
}
