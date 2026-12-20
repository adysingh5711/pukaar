// Single source for SEO values: absolute URLs, last-modified date, shared metadata and JSON-LD nodes.
// Every JSON-LD text value is built from the same data modules the pages render, so they cannot drift.
import type { Metadata } from "next";
import { faq, links, maker, routes, site } from "./content";
import { installPage, installWays, plain, type InstallStep } from "./install";
import { siteUrl } from "./site-url";

// Bump this by hand to today's date (YYYY-MM-DD) in the same commit that changes page content people read.
// Do not bump it for code-only changes: sitemap lastmod and dateModified stay honest that way. Used by sitemap.xml and dateModified.
export const lastModified = "2026-12-21";

const origin = siteUrl.replace(/\/$/, "");
// The home page is the origin itself, which is also what Next writes for its canonical.
export const abs = (path: string) => (path === "/" ? origin : origin + path);

const id = {
  org: `${origin}/#organization`,
  website: `${origin}/#website`,
  app: `${origin}/#software`,
  maker: `${origin}/#maker`,
};
const ref = (key: keyof typeof id) => ({ "@id": id[key] });

// Canonical, Open Graph and Twitter tags for one page. The image comes from app/opengraph-image.tsx.
// ownImage: the route has its own opengraph-image and twitter-image files, so no shared image is set here.
export function pageMeta({ title, description, path, ownImage = false }: { title: string; description: string; path: string; ownImage?: boolean }): Metadata {
  return {
    title,
    description,
    alternates: { canonical: path },
    // Explicit and snippet-eligible: no nosnippet, no max-snippet:0.
    robots: { index: true, follow: true, "max-image-preview": "large", "max-snippet": -1 },
    openGraph: { type: "website", url: path, siteName: site.name, locale: "en_US", title, description, ...(!ownImage && { images: [{ url: "/opengraph-image", type: "image/png", width: 1200, height: 630, alt: title }] }) },
    twitter: { card: "summary_large_image", title, description, ...(!ownImage && { images: ["/twitter-image"] }) },
  };
}

// Descriptor from docs/idea-docs/Pukaar-Website-Communications-Program.md.
const descriptor =
  "Pukaar is a community app and tool for any shared place, such as a pop-up city, a camp, a building or a neighborhood. Members report problems, chat, meet and show what they built. The showcase is visible only to members. Each member's app keeps a full copy of the site's record once synced, and no company server holds the only copy. Pukaar shows a reported fix as done only after the reporter, or two other residents, confirm it.";

// Site-wide entities. Rendered once in the root layout.
export const siteGraph = {
  "@context": "https://schema.org",
  "@graph": [
    // The footer shows the name, the logo and the GitHub link, so these facts are visible on every page.
    {
      "@type": "Organization",
      "@id": id.org,
      name: site.name,
      url: abs("/"),
      logo: abs("/brand/pukaar-logo-color.svg"),
      sameAs: [links.repo, links.wiki],
      founder: ref("maker"),
      contactPoint: {
        "@type": "ContactPoint",
        contactType: "customer support",
        url: abs(routes.contact),
        availableLanguage: "en",
      },
    },
    // Named on the About page and in the repo's trusted-signer entry.
    {
      "@type": "Person",
      "@id": id.maker,
      name: maker.name,
      url: maker.github,
      sameAs: [maker.github],
    },
    {
      "@type": "WebSite",
      "@id": id.website,
      url: abs("/"),
      name: site.name,
      description: site.description,
      inLanguage: "en",
      publisher: ref("org"),
    },
    {
      "@type": "SoftwareApplication",
      "@id": id.app,
      name: site.name,
      alternateName: ["Pukaar Logos Basecamp app", "Pukaar community tool"],
      description: descriptor,
      url: abs("/"),
      applicationCategory: "SocialNetworkingApplication",
      applicationSubCategory: "Community app",
      operatingSystem: "macOS (Apple silicon), Linux (64-bit)",
      softwareVersion: site.version.replace(/^v/, ""),
      softwareRequirements: "Logos Basecamp 0.3.1 or higher",
      downloadUrl: links.release,
      license: ["https://opensource.org/license/mit", "https://www.apache.org/licenses/LICENSE-2.0"],
      offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
      sameAs: [links.repo],
      author: ref("maker"),
      publisher: ref("org"),
    },
  ],
};

const webPage = (path: string, name: string, description: string, type = "WebPage") => ({
  "@type": type,
  "@id": `${abs(path)}#webpage`,
  url: abs(path),
  name,
  description,
  inLanguage: "en",
  dateModified: lastModified,
  isPartOf: ref("website"),
  about: ref("app"),
});

const faqPage = (path: string, items: { q: string; a: string }[]) => ({
  "@type": "FAQPage",
  "@id": `${abs(path)}#faq`,
  isPartOf: { "@id": `${abs(path)}#webpage` },
  mainEntity: items.map((f) => ({
    "@type": "Question",
    name: f.q,
    acceptedAnswer: { "@type": "Answer", text: f.a },
  })),
});

const breadcrumb = (path: string, label: string) => ({
  "@type": "BreadcrumbList",
  "@id": `${abs(path)}#breadcrumb`,
  itemListElement: [
    // "Home" is the visible first crumb on the page (app/install/page.tsx). Keep the two in step.
    { "@type": "ListItem", position: 1, name: "Home", item: abs("/") },
    { "@type": "ListItem", position: 2, name: label, item: abs(path) },
  ],
});

const graph = (...nodes: object[]) => ({ "@context": "https://schema.org", "@graph": nodes });

export const homeGraph = graph(webPage("/", site.title, site.description), faqPage("/", faq));

// Text of one step as the page shows it: body, copy link, file names, link sentence and note.
const stepText = (s: InstallStep) =>
  plain(
    [s.text, s.copyUrl, s.files && s.files.map((f) => f.name).join(", "), s.after?.text, s.note].filter(Boolean).join(" "),
  );

const howToStep = (s: InstallStep, position: number) => ({
  "@type": "HowToStep",
  position,
  name: s.name,
  text: stepText(s),
  url: `${abs(installPage.path)}#${s.id}`,
  ...(s.image && { image: abs(s.image.src) }),
});

// One HowTo per way, from the same data the page renders.
const howTo = (w: (typeof installWays.ways)[number]) => ({
  "@type": "HowTo",
  "@id": `${abs(installPage.path)}#howto-${w.id}`,
  name: w.title,
  description: w.intro,
  isPartOf: { "@id": `${abs(installPage.path)}#webpage` },
  step: w.steps.map((s, n) => howToStep(s, n + 1)),
});

export const installGraph = graph(
  webPage(installPage.path, installPage.title, installPage.description),
  ...installWays.ways.map(howTo),
  breadcrumb(installPage.path, "Install"),
);

const withCrumb = (page: object, path: string) => ({ ...page, breadcrumb: { "@id": `${abs(path)}#breadcrumb` } });

export const aboutGraph = (title: string, description: string) =>
  graph(withCrumb(webPage(routes.about, title, description, "AboutPage"), routes.about), breadcrumb(routes.about, "About"));

export const contactGraph = (title: string, description: string) =>
  graph(withCrumb(webPage(routes.contact, title, description, "ContactPage"), routes.contact), breadcrumb(routes.contact, "Contact"));
