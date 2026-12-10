import type { Metadata } from "next";
import { GithubIcon } from "@/components/GithubIcon";
import { Button } from "@/components/Button";
import { CallCard } from "@/components/CallCard";
import { ClosureSteps } from "@/components/ClosureSteps";
import { Reveal } from "@/components/Reveal";
import { Scene } from "@/components/Scene";
import { Section } from "@/components/Section";
import { Shot } from "@/components/Shot";
import { JsonLd } from "@/components/JsonLd";
import { homeGraph, pageMeta } from "@/lib/seo";
import { closure, faq, hero, images, install, links, pilot, pillars, problem, record, roles, routes, site, together } from "@/lib/content";
import { status, statusLabels, type StatusState } from "@/lib/status";

export const metadata: Metadata = pageMeta({ title: site.title, description: site.description, path: routes.home });

const i = (n: number) => ({ "--i": n }) as React.CSSProperties;
const tone: Record<StatusState, string> = {
  works: "text-ok border-ok/40",
  shipped: "text-ink border-line",
  limited: "text-amber border-amber/40",
  planned: "text-dim border-line",
  none: "text-signal border-signal/50",
};

export default function Home() {
  return (
    <>
      <JsonLd data={homeGraph} />
      {/* Hero: the liner, the rule, and the call card as the visual. */}
      <section className="relative isolate overflow-hidden pt-32 pb-20 lg:pt-36">
        <div className="mx-auto grid w-full max-w-7xl gap-x-16 gap-y-10 px-5 sm:px-8 lg:grid-cols-12">
          <div className="lg:col-span-7">
            <p className="load font-mono text-xs text-bronze" style={i(0)}>
              {hero.meaning}
            </p>
            <h1 className="load mt-5 font-serif text-[clamp(2.9rem,5.6vw,5.4rem)] leading-[0.95] tracking-[-0.025em] text-balance" style={i(1)}>
              {hero.title}
            </h1>
            <p className="load mt-6 font-serif text-2xl text-signal italic sm:text-3xl" style={i(2)}>
              {hero.proof}
            </p>
            <p className="load mt-6 max-w-xl text-lg leading-relaxed text-dim" style={i(3)}>
              {hero.lede}
            </p>
          </div>
          <div className="lg:col-span-5 lg:col-start-8 lg:row-span-2 lg:row-start-1 lg:self-center">
            <CallCard start={4} />
          </div>
          <div className="lg:col-span-7">
            <ul aria-label="What Pukaar does" className="load flex flex-wrap items-center gap-x-3 gap-y-1 font-serif text-xl sm:text-2xl" style={i(5)}>
              {hero.pillars.map((p, n) => (
                <li key={p} className="flex items-center gap-3">
                  {n > 0 && <span aria-hidden className="text-signal">·</span>}
                  {p}
                </li>
              ))}
            </ul>
            <p className="load mt-5 max-w-xl font-mono text-xs leading-relaxed text-bronze" style={i(6)}>
              {hero.limits}
            </p>
            <div className="load mt-8 flex flex-wrap items-center gap-3" style={i(7)}>
              <Button href={routes.install} solid>
                Install {site.version}
              </Button>
              <Button href={links.repo} label="GitHub" className="min-w-11 !px-3.5">
                <GithubIcon />
              </Button>
            </div>
          </div>
        </div>
      </section>

      {/* The problem */}
      <Section label="§ today" title={problem.title} lede={problem.lede} className="border-t border-line">
        <div className="mt-16 grid gap-12 md:grid-cols-12">
          <Reveal className="md:col-span-5">
            <Scene img={images.streetlight} sizes="(min-width: 1280px) 480px, (min-width: 768px) 40vw, 100vw" />
          </Reveal>
          <div className="md:col-span-7">
            {problem.rows.map((r, n) => (
              <Reveal key={r.label} i={n} className="grid gap-3 border-t border-line py-8 sm:max-md:grid-cols-[12rem_1fr] lg:grid-cols-[12rem_1fr]">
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

      {/* One app: four pillars, each links to its section */}
      <Section id="app" label="§ one app" title={pillars.title} lede={pillars.lede} className="border-t border-line">
        <ul className="mt-16 grid gap-x-10 sm:grid-cols-2 lg:grid-cols-4">
          {pillars.tiles.map((t, n) => (
            <Reveal as="li" key={t.title} i={n} className="border-t border-line">
              <a href={t.href} className="group flex h-full flex-col pt-6 pb-10">
                <span aria-hidden className="font-mono text-xs text-bronze">
                  0{n + 1}
                </span>
                <h3 className="mt-6 font-serif text-4xl leading-none">{t.title}</h3>
                <p className="mt-4 flex-1 leading-relaxed text-dim">{t.body}</p>
                <span className="label mt-8 text-ink transition-colors group-hover:text-signal">
                  {t.more} <span aria-hidden>↓</span>
                </span>
              </a>
            </Reveal>
          ))}
        </ul>
      </Section>

      {/* Together: chat, groups, meetings, Showcase */}
      <Section id="together" label="§ together" title={together.title} lede={together.lede} className="border-t border-line">
        <div className="mt-16 grid gap-x-10 gap-y-16 md:grid-cols-2">
          {together.items.map((t, n) => (
            <Reveal key={t.shot} i={n % 2}>
              <Shot name={t.shot} alt={t.alt} sizes="(min-width: 1280px) 600px, (min-width: 768px) 50vw, 100vw" />
              <h3 className="mt-6 font-serif text-3xl">{t.title}</h3>
              <p className="mt-2 max-w-lg leading-relaxed text-dim">{t.body}</p>
            </Reveal>
          ))}
        </div>
        <dl className="mt-20 grid gap-x-10 md:grid-cols-2">
          {together.rule.map((r, n) => (
            <div key={r.k} className="border-t border-line py-6">
              <dt className={`label ${n ? "text-dim" : "text-signal"}`}>{r.k}</dt>
              <dd className="mt-3 text-lg leading-relaxed">{r.v}</dd>
            </div>
          ))}
        </dl>
      </Section>

      {/* Who is in charge */}
      <Section id="roles" label="§ who is in charge" title={roles.title} lede={roles.lede} className="border-t border-line">
        <div className="mt-16 grid gap-x-10 sm:grid-cols-2 lg:grid-cols-4">
          {roles.list.map((r, n) => (
            <Reveal key={r.name} i={n} className="border-t border-line py-8">
              <h3 className="font-serif text-5xl leading-none">{r.name}</h3>
              <p className="label mt-6 text-ok">Can</p>
              <p className="mt-2 leading-relaxed text-dim">{r.can}</p>
              <p className="label mt-6 border-t border-line pt-4 text-signal">Cannot</p>
              <p className="mt-2 leading-relaxed">{r.cannot}</p>
            </Reveal>
          ))}
        </div>
        <div className="mt-20 grid gap-8 lg:grid-cols-12 lg:items-start">
          <Reveal className="lg:col-span-7">
            <Scene img={images.steward} caption="A steward claims the fix and says what was done." sizes="(min-width: 1280px) 700px, (min-width: 1024px) 58vw, 100vw" />
          </Reveal>
          <Reveal className="lg:col-span-5" i={1}>
            <blockquote className="font-serif text-3xl leading-tight sm:text-4xl">{roles.committee}</blockquote>
            <p className="label mt-5 text-bronze">For committees</p>
            <Scene img={images.confirm} caption="The reporter, or two other residents, confirm it." sizes="288px" className="mt-10 max-w-[18rem]" />
          </Reveal>
        </div>
      </Section>

      {/* The record */}
      <Section id="record" label="§ the record" title={record.title} lede={record.lede} className="border-t border-line">
        <Reveal className="mt-16 overflow-x-auto rounded-[18px] border border-line">
          <table className="w-full min-w-[40rem] font-mono text-xs sm:text-sm">
            <caption className="label border-b border-line px-5 py-3 text-left text-dim">Illustration: signed events, in order</caption>
            <thead className="sr-only">
              <tr>
                <th scope="col">Event</th>
                <th scope="col">Author</th>
                <th scope="col">Action</th>
                <th scope="col">Note</th>
                <th scope="col">Hash</th>
              </tr>
            </thead>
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
            <Shot name={record.shot.name} alt={record.shot.alt} sizes="(min-width: 1280px) 700px, (min-width: 1024px) 58vw, 100vw" />
          </Reveal>
        </div>
        <Reveal className="mt-20">
          <h3 className="font-serif text-4xl">{record.statusTitle}</h3>
          <table className="mt-6 w-full border-b border-line text-left max-sm:block">
              <caption className="sr-only">Status of each part of Pukaar {site.version}</caption>
              <thead className="label text-dim max-sm:sr-only">
                <tr>
                  <th scope="col" className="py-3 pr-3 font-normal">Part</th>
                  <th scope="col" className="px-3 py-3 font-normal">State</th>
                  <th scope="col" className="py-3 pl-3 font-normal">Note</th>
                </tr>
              </thead>
              <tbody className="max-sm:block">
                {status.map((s) => (
                  <tr key={s.item} className="border-t border-line align-top max-sm:grid max-sm:grid-cols-[1fr_auto] max-sm:gap-x-4 max-sm:gap-y-2 max-sm:py-4">
                    <th scope="row" className="py-4 pr-3 font-medium max-sm:p-0">{s.item}</th>
                    <td className="px-3 py-4 max-sm:p-0">
                      <span className={`label inline-block rounded-full border px-3 py-1 text-[10px] whitespace-nowrap ${tone[s.state]}`}>
                        {statusLabels[s.state]}
                      </span>
                    </td>
                    <td className="py-4 pl-3 leading-relaxed text-dim max-sm:col-span-2 max-sm:p-0">{s.note}</td>
                  </tr>
                ))}
              </tbody>
            </table>
        </Reveal>
      </Section>

      {/* Pilot account */}
      <Section id="pilot" label="§ the pilot" title={pilot.title} className="border-t border-line">
        <div className="mt-10 grid gap-6 md:grid-cols-12">
          <div className="md:col-span-7 md:col-start-4">
            {pilot.body.map((p) => (
              <Reveal key={p}>
                <p className="mb-4 text-lg leading-relaxed">{p}</p>
              </Reveal>
            ))}
            <Reveal>
              <p className="font-mono text-xs text-bronze">{pilot.note}</p>
            </Reveal>
          </div>
        </div>
        <dl className="mt-14 grid gap-x-10 sm:grid-cols-2 lg:grid-cols-4">
          {pilot.figures.map((f) => (
            <div key={f} className="border-t border-line py-6">
              <dt className="label text-dim">{f}</dt>
              <dd className="mt-4 font-serif text-3xl text-dim italic">{pilot.pending}</dd>
            </div>
          ))}
        </dl>
      </Section>

      {/* Install teaser: the full guide lives on /install */}
      <Section id="install" label="§ install" title={install.title} lede={install.lede} className="border-t border-line">
        <ol className="mt-16 grid gap-10 md:grid-cols-3">
          {install.steps.map((s, n) => (
            <Reveal as="li" key={s.title} i={n} className="min-w-0 border-t border-line pt-6">
              <span aria-hidden className="font-serif text-6xl leading-none text-signal">{n + 1}</span>
              <h3 className="mt-4 font-serif text-3xl">{s.title}</h3>
              <p className="mt-2 leading-relaxed text-dim">{s.body}</p>
            </Reveal>
          ))}
        </ol>
        <Reveal className="mt-14 flex flex-wrap items-center gap-x-6 gap-y-4">
          <Button href={routes.install} solid>
            Full install guide
          </Button>
          <p className="font-mono text-xs text-bronze">{install.phone}</p>
        </Reveal>
      </Section>

      {/* FAQ */}
      <Section id="faq" label="§ questions" title="Questions people ask first." className="border-t border-line">
        <div className="mt-16 grid gap-12 md:grid-cols-12">
          <div className="md:col-span-4">
            <Reveal className="md:sticky md:top-28">
              <Scene img={images.courtyard} sizes="(min-width: 1280px) 400px, (min-width: 768px) 30vw, 100vw" />
            </Reveal>
          </div>
          <div className="border-b border-line md:col-span-8">
            {faq.map((f, n) => (
              <Reveal key={f.q} i={n % 4}>
                <details className="group border-t border-line">
                  <summary className="flex cursor-pointer list-none items-center justify-between gap-6 py-6 font-serif text-2xl transition-colors hover:text-signal sm:text-3xl">
                    {f.q}
                    <span aria-hidden className="plus font-sans text-2xl font-light text-dim">+</span>
                  </summary>
                  <p className="max-w-2xl pb-7 text-lg leading-relaxed text-dim">
                    {f.a}
                  </p>
                </details>
              </Reveal>
            ))}
          </div>
        </div>
      </Section>
    </>
  );
}
