// Shared layout for the policy pages: serif title, dated line, readable body.
// Pages write plain h2, p, ul and a. The classes below style them.
export const legalUpdated = "21 December 2026";

const body = [
  "mt-10 max-w-[68ch] text-[1.0625rem] leading-[1.7]",
  "[&_p]:mt-4 [&_p:first-child]:mt-0",
  "[&_h2]:mt-16 [&_h2]:font-serif [&_h2]:text-3xl [&_h2]:leading-tight [&_h2]:tracking-[-0.01em] [&_h2]:text-balance",
  "[&_h2+*]:!mt-4",
  "[&_ul]:mt-4 [&_ul]:list-disc [&_ul]:space-y-2 [&_ul]:pl-5 [&_ul]:marker:text-bronze",
  "[&_a]:text-ink [&_a]:underline [&_a]:underline-offset-4 [&_a:hover]:text-signal",
].join(" ");

import { Breadcrumb } from "./Breadcrumb";

export function LegalPage({ title, crumb, byline, children }: { title: string; crumb?: string; byline?: React.ReactNode; children: React.ReactNode }) {
  return (
    <article className="mx-auto max-w-7xl px-5 pt-32 pb-24 sm:px-8 md:pt-40 md:pb-32">
      {crumb && <Breadcrumb label={crumb} />}
      <h1 className="font-serif text-[clamp(2.75rem,7vw,5.5rem)] leading-[0.95] tracking-[-0.025em] text-balance">{title}</h1>
      <p className="mt-6 font-mono text-xs text-bronze">Last updated {legalUpdated}</p>
      {byline && <p className="mt-2 font-mono text-xs text-bronze">{byline}</p>}
      <div className={body}>{children}</div>
    </article>
  );
}
