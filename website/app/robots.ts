import type { MetadataRoute } from "next";
import { abs } from "@/lib/seo";

// Deliberate, per docs/idea-docs/seo_execution_plan_updated.md (phase 2.5): everything is public, and the crawlers
// that matter (search and AI answer engines) are named and allowed. Blocking them would remove the site from AI answers.
// /basecamp is a rewrite to a JSON manifest. It is not listed in the sitemap, so it needs no rule.
// Vercel adds noindex to preview deployments itself.
const crawlers = [
  "Googlebot",
  "Bingbot",
  "Google-Extended",
  "GPTBot",
  "OAI-SearchBot",
  "ChatGPT-User",
  "ClaudeBot",
  "Claude-SearchBot",
  "PerplexityBot",
  "Applebot",
  "DuckDuckBot",
];

export default function robots(): MetadataRoute.Robots {
  return {
    rules: [...crawlers, "*"].map((userAgent) => ({ userAgent, allow: "/" })),
    sitemap: abs("/sitemap.xml"),
  };
}
