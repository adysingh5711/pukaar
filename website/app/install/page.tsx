import type { Metadata } from "next";
import Link from "next/link";
import { Button } from "@/components/Button";
import { Reveal } from "@/components/Reveal";
import { Section } from "@/components/Section";
import { Rich } from "@/components/install/Rich";
import { Steps } from "@/components/install/Steps";
import { JsonLd } from "@/components/JsonLd";
import { installGraph, pageMeta } from "@/lib/seo";
import {
  installAfter,
  installFooter,
  installHelp,
  installHero,
  installLimits,
  installNeeds,
  installPage,
  installWays,
} from "@/lib/install";

export const metadata: Metadata = pageMeta({ ...installPage, ownImage: true });

const section = "border-t border-line !py-16 md:!py-24";
const link = "text-ink underline underline-offset-4 hover:text-signal";

export default function InstallPage() {
  const { question } = installFooter;
  return (
    <>
      <JsonLd data={installGraph} />
      <section className="mx-auto max-w-7xl px-5 pt-32 pb-16 sm:px-8 md:pt-40 md:pb-24">
        {/* Matches the BreadcrumbList in lib/seo.ts. */}
        <nav aria-label="Breadcrumb" className="load mb-6 font-mono text-xs text-bronze" style={{ "--i": 0 } as React.CSSProperties}>
          <ol className="flex gap-2">
            <li>
              <Link href="/" className="underline-offset-4 hover:text-signal hover:underline">Home</Link>
            </li>
            <li aria-hidden>/</li>
            <li aria-current="page">Install</li>
          </ol>
        </nav>
        <p className="load font-mono text-xs text-bronze" style={{ "--i": 0 } as React.CSSProperties}>
          {installHero.label}
        </p>
        <h1 className="load mt-5 font-serif text-[clamp(3.5rem,9vw,8rem)] leading-[0.92] tracking-[-0.025em]" style={{ "--i": 1 } as React.CSSProperties}>
          {installHero.title}
        </h1>
        <div className="load mt-8 max-w-3xl" style={{ "--i": 2 } as React.CSSProperties}>
          <p className="text-xl leading-relaxed">{installHero.lede}</p>
          <p className="mt-5 font-mono text-xs text-bronze">{installHero.version}</p>
          <nav aria-label="Related pages" className="mt-9 flex flex-wrap gap-3">
            {installHero.related.map((r) => (
              <Button key={r.href} href={r.href}>
                {r.label}
              </Button>
            ))}
          </nav>
          <nav aria-label="On this page" className="mt-4 flex flex-wrap gap-x-5 gap-y-1 font-mono text-xs text-bronze">
            {installHero.jump.map((j) => (
              <a key={j.href} href={j.href} className="py-1 underline-offset-4 hover:text-signal hover:underline">
                {j.label}
              </a>
            ))}
          </nav>
        </div>
      </section>

      <Section id={installNeeds.id} label={installNeeds.label} title={installNeeds.title} className={section}>
        <ul className="mt-12 grid gap-x-10 md:grid-cols-2">
          {installNeeds.items.map((n, i) => (
            <Reveal as="li" key={n.name} i={i} className="border-t border-line py-7">
              <h3 className="font-serif text-3xl leading-tight">{n.name}</h3>
              <p className="mt-3 leading-relaxed text-dim"><Rich text={n.text} /></p>
              {"link" in n && n.link && (
                <div className="mt-5">
                  <Button href={n.link.href} solid>
                    {n.link.label}
                  </Button>
                </div>
              )}
            </Reveal>
          ))}
        </ul>
        <p className="mt-6 font-mono text-xs text-bronze">{installNeeds.soon}</p>
      </Section>

      <Section id={installWays.id} label={installWays.label} title={installWays.title} lede={installWays.lede} className={section}>
        <ul className="mt-12 grid gap-x-10 gap-y-6 sm:grid-cols-2">
          {installWays.ways.map((w) => (
            <li key={w.id} className="border-t border-line">
              <a href={`#${w.id}`} className="group block h-full pt-6 pb-2">
                <span className="label text-bronze">{w.label}{w.card.tag && ` · ${w.card.tag}`}</span>
                <span className="mt-3 block font-serif text-3xl leading-tight transition-colors group-hover:text-signal">
                  {w.card.name} <span aria-hidden>↓</span>
                </span>
                <span className="mt-3 block leading-relaxed text-dim">{w.card.text}</span>
              </a>
            </li>
          ))}
        </ul>

        {installWays.ways.map((w, n) => (
          <section key={w.id} id={w.id} aria-labelledby={`${w.id}-h`} className="mt-20">
            <h3 id={`${w.id}-h`} className="font-serif text-4xl leading-none tracking-[-0.01em] sm:text-5xl">
              {`${w.label}: ${w.title}`}
            </h3>
            <p className="mt-5 max-w-2xl text-lg leading-relaxed text-dim">{w.intro}</p>
            <Steps steps={w.steps} firstShotEager={n === 0} />
          </section>
        ))}
      </Section>

      <Section id={installAfter.id} label={installAfter.label} title={installAfter.title} className={section}>
        <Steps steps={installAfter.steps} level={3} />
        <h3 className="mt-10 font-serif text-3xl leading-tight">{installAfter.expectTitle}</h3>
        <ul className="mt-6 max-w-3xl border-b border-line">
          {installAfter.expect.map((t, i) => (
            <Reveal as="li" key={t} i={i} className="flex gap-4 border-t border-line py-5 text-lg leading-relaxed">
              <span aria-hidden className="mt-3 size-1.5 shrink-0 rounded-full bg-signal" />
              <span><Rich text={t} /></span>
            </Reveal>
          ))}
        </ul>
      </Section>

      <Section id={installHelp.id} label={installHelp.label} title={installHelp.title} className={section}>
        <ul className="mt-12 grid gap-x-10 md:grid-cols-2">
          {installHelp.items.map((h, i) => (
            <Reveal as="li" key={h.problem} i={i % 2} className="border-t border-line py-7">
              <h3 className="font-serif text-2xl leading-tight"><Rich text={h.problem} /></h3>
              <p className="mt-3 leading-relaxed text-dim"><Rich text={h.fix} /></p>
            </Reveal>
          ))}
        </ul>
      </Section>

      <Section id={installLimits.id} label={installLimits.label} title={installLimits.title} className={section}>
        <ul className="mt-12 max-w-3xl border-b border-line">
          {installLimits.items.map((t, i) => (
            <Reveal as="li" key={t} i={i} className="flex gap-4 border-t border-line py-5 text-lg leading-relaxed">
              <span aria-hidden className="mt-3 size-1.5 shrink-0 rounded-full bg-signal" />
              {t}
            </Reveal>
          ))}
        </ul>
        <Reveal className="mt-14 border-t border-line pt-6">
          <p className="leading-relaxed text-dim">
            {question.text}{" "}
            <Link href={question.href} className={link}>{question.linkText}</Link>
          </p>
          <p className="mt-5 font-mono text-xs leading-relaxed text-bronze">
            {installFooter.text}{" "}
            <a href={installFooter.links[0].href} className={link}>{installFooter.links[0].label}</a> and{" "}
            <a href={installFooter.links[1].href} className={link}>{installFooter.links[1].label}</a>
          </p>
        </Reveal>
      </Section>
    </>
  );
}
