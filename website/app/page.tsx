import Image from "next/image";
import { Button } from "@/components/Button";
import { CallCard } from "@/components/CallCard";
import { ClosureSteps } from "@/components/ClosureSteps";
import { CopyField } from "@/components/CopyField";
import { Marquee } from "@/components/Marquee";
import { Reveal } from "@/components/Reveal";
import { Scene } from "@/components/Scene";
import { Section } from "@/components/Section";
import { Shot } from "@/components/Shot";
import { closure, faq, hero, images, install, links, p2p, problem, record, roles, screens, site } from "@/lib/content";

const i = (n: number) => ({ "--i": n }) as React.CSSProperties;
// Lines the screen rail up with the max-w-7xl content edge.
const gutter = "max(1.25rem, calc((100vw - 80rem) / 2 + 2rem))";
const themes = [
  { id: "theme-auto", label: "System" },
  { id: "theme-light", label: "Light" },
  { id: "theme-dark", label: "Dark" },
];

export default function Home() {
  return (
    <>
      {/* Hero */}
      <section className="relative isolate flex min-h-dvh items-end overflow-hidden pt-28 pb-16">
        <div className="scene absolute inset-x-0 top-0 -z-10 h-[78%] overflow-hidden">
          <Image src={images.hero.src} alt={images.hero.alt} fill priority sizes="100vw" className="parallax object-cover" />
          <div className="absolute inset-0 bg-gradient-to-b from-bg/20 via-bg/60 to-bg" />
        </div>
        <div className="mx-auto grid w-full max-w-7xl items-end gap-12 px-5 sm:px-8 lg:grid-cols-12">
          <div className="lg:col-span-12 xl:col-span-8">
            <p className="load font-mono text-xs text-bronze" style={i(0)}>
              {hero.meaning}
            </p>
            <h1 className="mt-5 font-serif text-[clamp(3rem,6.6vw,6rem)] leading-[0.92] tracking-[-0.025em]">
              {hero.title.map((line, n) => (
                <span key={line} className="load block" style={i(n + 1)}>
                  {line}
                </span>
              ))}
            </h1>
            <p className="load mt-8 max-w-xl text-lg leading-relaxed text-dim" style={i(4)}>
              {hero.lede}
            </p>
            <div className="load mt-9 flex flex-wrap gap-3" style={i(5)}>
              <Button href="#install" solid>
                Get {site.version}
              </Button>
              <Button href="#closure">How a fix closes</Button>
            </div>
          </div>
          <div className="lg:col-span-7 xl:col-span-4">
            <CallCard start={5} />
          </div>
        </div>
      </section>

      <Marquee />

      {/* The problem */}
      <Section label="§ today" title={problem.title} lede={problem.lede}>
        <div className="mt-16 grid gap-12 md:grid-cols-12">
          <Reveal className="md:col-span-5">
            <Scene img={images.streetlight} sizes="(min-width: 768px) 40vw, 100vw" />
          </Reveal>
          <div className="md:col-span-7">
            {problem.rows.map((r, n) => (
              <Reveal key={r.label} i={n} className="grid gap-3 border-t border-line py-8 sm:grid-cols-[12rem_1fr]">
                <h3 className="font-serif text-4xl leading-none">{r.label}</h3>
                <p className="text-lg leading-relaxed text-dim">{r.body}</p>
              </Reveal>
            ))}
            <Reveal className="border-t border-line pt-6">
              <p className="font-mono text-xs leading-relaxed text-bronze">{problem.source}</p>
            </Reveal>
          </div>
        </div>
      </Section>

      {/* How closure works */}
      <Section id="closure" label="§ a fault's life" title={closure.title} lede={closure.lede} className="border-t border-line">
        <ClosureSteps />
      </Section>

      {/* Nothing deleted */}
      <Section id="record" label="§ the record" title={record.title} lede={record.lede} className="border-t border-line">
        <Reveal className="mt-16 overflow-x-auto rounded-[18px] border border-line bg-bg-2">
          <table className="w-full min-w-[40rem] font-mono text-xs sm:text-sm">
            <caption className="label border-b border-line px-5 py-3 text-left text-dim">Illustration: signed events, in order</caption>
            <tbody>
              {record.events.map((e) => (
                <tr key={e.hash} className="border-b border-line last:border-0">
                  <td className="px-5 py-3 text-bronze">#{e.seq}</td>
                  <td className="px-3 py-3">{e.author}</td>
                  <td className={`px-3 py-3 ${e.rejected ? "text-signal" : "text-ok"}`}>{e.action}</td>
                  <td className="px-3 py-3 text-dim">{e.note}</td>
                  <td className="px-5 py-3 text-right text-bronze">{e.hash}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </Reveal>
        <div className="mt-16 grid gap-12 lg:grid-cols-12">
          <dl className="lg:col-span-5">
            {record.facts.map((f, n) => (
              <Reveal key={f.k} i={n} className="border-t border-line py-7">
                <dt className="font-serif text-3xl">{f.k}</dt>
                <dd className="mt-2 leading-relaxed text-dim">{f.v}</dd>
              </Reveal>
            ))}
          </dl>
          <Reveal className="lg:col-span-7" i={1}>
            <Shot name={record.shot.name} alt={record.shot.alt} />
          </Reveal>
        </div>
      </Section>

      {/* Peer to peer */}
      <section className="border-t border-line">
        <Reveal className="mx-auto max-w-[96rem] px-2 pt-2 sm:px-3">
          <Scene img={images.meeting} sizes="100vw" />
        </Reveal>
        <Section label="§ peer to peer" title={p2p.title} lede={p2p.lede} className="!pt-20">
          <div className="mt-16 grid gap-12 md:grid-cols-12">
            <ul className="md:col-span-6 md:col-start-4">
              {p2p.facts.map((f, n) => (
                <Reveal as="li" key={f} i={n} className="flex gap-4 border-t border-line py-6 text-lg leading-relaxed">
                  <span aria-hidden className="mt-3 size-1.5 shrink-0 rounded-full bg-signal" />
                  {f}
                </Reveal>
              ))}
            </ul>
            <Reveal className="md:col-span-3" i={2}>
              <p className="label text-dim">Built on Logos</p>
              <ul className="mt-4 flex flex-col gap-2">
                {p2p.modules.map((m) => (
                  <li key={m.module} className="rounded-xl border border-line px-4 py-3">
                    <p className="font-mono text-xs text-signal">{m.module}</p>
                    <p className="mt-1 text-sm text-dim">{m.part}</p>
                  </li>
                ))}
              </ul>
            </Reveal>
          </div>
        </Section>
      </section>

      {/* Product showcase */}
      <section id="screens" className="screens border-t border-line py-24 md:py-36">
        <div className="mx-auto flex max-w-7xl flex-wrap items-end justify-between gap-8 px-5 sm:px-8">
          <Reveal>
            <h2 className="font-serif text-5xl leading-[0.95] tracking-[-0.02em] sm:text-6xl lg:text-7xl">Every screen, both themes.</h2>
            <p className="mt-5 max-w-xl text-lg text-dim">Rendered from the Dhun Camp sample site. Scroll sideways.</p>
          </Reveal>
          <fieldset className="flex rounded-full border border-line p-1">
            <legend className="sr-only">Screenshot theme</legend>
            {themes.map((t, n) => (
              <label
                key={t.id}
                className="label cursor-pointer rounded-full px-4 py-2 text-dim transition-colors has-[:checked]:bg-ink has-[:checked]:text-bg has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-signal"
              >
                <input type="radio" name="shot-theme" id={t.id} defaultChecked={n === 0} className="sr-only" />
                {t.label}
              </label>
            ))}
          </fieldset>
        </div>
        <ul
          tabIndex={0}
          aria-label="App screens"
          className="mt-14 flex snap-x snap-mandatory gap-5 overflow-x-auto pb-6 [scrollbar-width:thin]"
          style={{ paddingInline: gutter, scrollPaddingInline: gutter }}
        >
          {screens.map((s, n) => (
            <Reveal as="li" key={s.name} i={n} className="w-[86vw] shrink-0 snap-start sm:w-[34rem] lg:w-[46rem]">
              <Shot name={s.name} alt={s.alt} sizes="(min-width: 1024px) 46rem, 86vw" />
              <p className="label mt-4 text-dim">
                <span className="text-bronze">{String(n + 1).padStart(2, "0")}</span> {s.label}
              </p>
            </Reveal>
          ))}
        </ul>
      </section>

      {/* Roles */}
      <Section label="§ who does what" title="Three roles, each with a limit." className="border-t border-line">
        <div className="mt-16 grid md:grid-cols-3">
          {roles.map((r, n) => (
            <Reveal key={r.name} i={n} className="border-t border-line py-8 md:border-t-0 md:border-l md:px-8 md:first:border-l-0 md:first:pl-0">
              <h3 className="font-serif text-6xl leading-none">{r.name}</h3>
              <p className="mt-6 leading-relaxed text-dim">{r.does}</p>
              <p className="mt-6 flex gap-3 border-t border-line pt-4 text-sm">
                <span aria-hidden className="mt-1.5 size-1.5 shrink-0 rounded-full bg-signal" />
                {r.limit}
              </p>
            </Reveal>
          ))}
        </div>
        <div className="mt-20 grid items-end gap-8 md:grid-cols-12">
          <Reveal className="md:col-span-7">
            <Scene img={images.steward} caption="A steward claims the fix and says what was done." />
          </Reveal>
          <Reveal className="md:col-span-5" i={1}>
            <Scene img={images.confirm} caption="The reporter, or two other residents, confirm it." sizes="(min-width: 768px) 40vw, 100vw" />
          </Reveal>
        </div>
      </Section>

      {/* Install */}
      <section id="install" className="relative isolate overflow-hidden border-t border-line">
        <Image src={images.texture.src} alt="" fill sizes="100vw" className="-z-10 object-cover opacity-[0.07] dark:opacity-[0.12]" />
        <Section label={`§ ${install.title.toLowerCase()}`} title={install.title} lede={install.lede}>
          <ol className="mt-16 grid gap-10 md:grid-cols-3">
            {install.steps.map((s, n) => (
              <Reveal as="li" key={s.title} i={n} className="min-w-0 border-t border-line pt-6">
                <span aria-hidden className="font-serif text-6xl leading-none text-signal">{n + 1}</span>
                <h3 className="mt-4 font-serif text-3xl">{s.title}</h3>
                <p className="mt-2 leading-relaxed text-dim">{s.body}</p>
                {n === 0 && (
                  <div className="mt-5">
                    <CopyField value={links.repoSource} />
                  </div>
                )}
              </Reveal>
            ))}
          </ol>
          <Reveal className="mt-14 flex flex-wrap items-center gap-3">
            <Button href={links.release} solid>
              Release v0.4.2
            </Button>
            <Button href={links.installPage}>Install page</Button>
            <Button href={links.basecamp}>Logos Basecamp</Button>
          </Reveal>
          <Reveal>
            <p className="mt-8 font-mono text-xs text-bronze">{install.cost}</p>
          </Reveal>
        </Section>
      </section>

      {/* FAQ */}
      <Section label="§ questions" title="Questions people ask first." className="border-t border-line">
        <div className="mt-16 grid gap-12 md:grid-cols-12">
          <div className="md:col-span-4">
            <Reveal className="md:sticky md:top-28">
              <Scene img={images.courtyard} sizes="(min-width: 768px) 30vw, 100vw" />
            </Reveal>
          </div>
          <div className="md:col-span-8">
            {faq.map((f, n) => (
              <Reveal key={f.q} i={n}>
                <details className="group border-t border-line">
                  <summary className="flex cursor-pointer list-none items-center justify-between gap-6 py-6 font-serif text-2xl transition-colors hover:text-signal sm:text-3xl">
                    {f.q}
                    <span aria-hidden className="plus font-sans text-2xl font-light text-dim">+</span>
                  </summary>
                  <p className="max-w-2xl pb-7 text-lg leading-relaxed text-dim">{f.a}</p>
                </details>
              </Reveal>
            ))}
          </div>
        </div>
      </Section>
    </>
  );
}
