"use client";

import { useEffect, useRef, useState } from "react";
import { closure } from "@/lib/content";
import { Shot } from "./Shot";

const pad = (n: number) => String(n).padStart(2, "0");

// Steps scroll on the left; the matching screen stays pinned on the right.
export function ClosureSteps() {
  const [active, setActive] = useState(0);
  const refs = useRef<(HTMLLIElement | null)[]>([]);

  useEffect(() => {
    const io = new IntersectionObserver(
      (entries) => {
        for (const e of entries) if (e.isIntersecting) setActive(Number((e.target as HTMLElement).dataset.step));
      },
      { rootMargin: "-45% 0px -45% 0px" },
    );
    refs.current.forEach((el) => el && io.observe(el));
    return () => io.disconnect();
  }, []);

  const { steps } = closure;
  return (
    <div className="mt-16 grid gap-12 lg:grid-cols-12 lg:gap-16">
      <ol className="lg:col-span-5">
        {steps.map((s, n) => (
          <li
            key={s.title}
            ref={(el) => {
              refs.current[n] = el;
            }}
            data-step={n}
            className={`border-t border-line py-12 transition-opacity duration-500 lg:flex lg:min-h-[64vh] lg:flex-col lg:justify-center ${
              n === active ? "lg:opacity-100" : "lg:opacity-35"
            }`}
          >
            <span aria-hidden className={`font-serif text-8xl leading-none transition-colors duration-500 ${n === active ? "text-signal" : "text-line"}`}>
              {pad(n + 1)}
            </span>
            <h3 className="mt-4 font-serif text-4xl leading-tight">{s.title}</h3>
            <p className="mt-3 max-w-md text-lg leading-relaxed text-dim">{s.body}</p>
            <Shot name={s.shot} alt={s.alt} className="mt-8 lg:hidden" />
          </li>
        ))}
      </ol>
      <div className="hidden lg:col-span-7 lg:block">
        <div className="sticky top-[max(7rem,calc(50vh-16rem))]">
          <div className="grid">
            {steps.map((s, n) => (
              <div
                key={s.shot}
                aria-hidden={n !== active}
                className={`col-start-1 row-start-1 transition duration-700 ease-[var(--ease)] ${
                  n === active ? "opacity-100" : "translate-y-3 opacity-0"
                }`}
              >
                <Shot name={s.shot} alt={s.alt} sizes="55vw" />
              </div>
            ))}
          </div>
          <p className="label mt-4 text-dim">
            <span className="text-ink">{pad(active + 1)}</span> / {pad(steps.length)} · {steps[active].title}
          </p>
        </div>
      </div>
    </div>
  );
}
