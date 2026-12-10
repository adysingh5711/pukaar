import type { MetadataRoute } from "next";
import { abs } from "@/lib/seo";

// Everything is public, including for AI crawlers. Vercel adds noindex to preview deployments itself.
export default function robots(): MetadataRoute.Robots {
  return { rules: { userAgent: "*", allow: "/" }, sitemap: abs("/sitemap.xml") };
}
