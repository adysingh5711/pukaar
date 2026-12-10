import { Reveal } from "@/components/Reveal";
import { CopyField } from "@/components/CopyField";
import type { InstallStep } from "@/lib/install";
import { Rich } from "./Rich";
import { ShotLink } from "./ShotLink";

// Real display width: 7 of 12 columns inside the 80rem page, full width below md.
const sizes = "(min-width: 1280px) 700px, (min-width: 768px) 56vw, calc(100vw - 2.5rem)";

// A numbered list of steps. Each li has a stable id. All text is server-rendered.
export function Steps({ steps, level = 4, firstShotEager }: { steps: InstallStep[]; level?: 3 | 4; firstShotEager?: boolean }) {
  const H = `h${level}` as "h3" | "h4";
  const eagerId = firstShotEager ? steps.find((s) => s.image)?.id : undefined;
  return (
    <ol className="mt-10">
      {steps.map((s, n) => {
        return (
          <Reveal as="li" key={s.id}>
            <div id={s.id} className="grid gap-8 border-t border-line py-10 md:grid-cols-12 md:gap-10">
            <div className={`min-w-0 ${s.image ? "md:col-span-5" : "md:col-span-12 md:max-w-3xl"}`}>
              <span aria-hidden className="font-serif text-6xl leading-none text-signal">{n + 1}</span>
              <H className="mt-4 font-serif text-3xl leading-tight">{s.name}</H>
              <p className="mt-3 leading-relaxed text-dim"><Rich text={s.text} /></p>
              {s.paths && (
                <ul className="mt-5 border-b border-line">
                  {s.paths.map((p) => (
                    <li key={p.name} className="border-t border-line py-3 leading-relaxed">
                      <strong className="font-semibold">{p.name}.</strong> <span className="text-dim"><Rich text={p.text} /></span>
                    </li>
                  ))}
                </ul>
              )}
              {s.copyUrl && (
                <div className="mt-5">
                  <CopyField value={s.copyUrl} />
                </div>
              )}
              {s.files && (
                <ol className="mt-5 border-b border-line font-mono text-sm">
                  {s.files.map((f, k) => (
                    <li key={f.name} className="flex gap-3 border-t border-line py-3">
                      <span aria-hidden className="text-bronze">{k + 1}</span>
                      <span className="min-w-0 break-words">
                        <a href={f.href} className="text-signal underline underline-offset-4">{f.name}</a>
                        <span className="text-dim"> ({f.what})</span>
                      </span>
                    </li>
                  ))}
                </ol>
              )}
              {s.after && (
                <p className="mt-5 leading-relaxed text-dim">
                  {s.after.text.split(s.after.linkText).flatMap((part, k, all) =>
                    k < all.length - 1
                      ? [part, <a key={k} href={s.after!.href} className="text-ink underline underline-offset-4 hover:text-signal">{s.after!.linkText}</a>]
                      : [part],
                  )}
                </p>
              )}
              {s.note && (
                <p className="mt-5 border-l border-signal pl-4 text-sm leading-relaxed text-dim">
                  <Rich text={s.note} />
                </p>
              )}
            </div>
            {s.image && (
              <div className="min-w-0 md:col-span-7">
                <ShotLink image={s.image} sizes={sizes} eager={s.id === eagerId} />
              </div>
            )}
            </div>
          </Reveal>
        );
      })}
    </ol>
  );
}
