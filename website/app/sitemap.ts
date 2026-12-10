import type { MetadataRoute } from "next";
import { routes } from "@/lib/content";
import { abs, lastModified } from "@/lib/seo";

export default function sitemap(): MetadataRoute.Sitemap {
  return Object.values(routes).map((path) => ({ url: abs(path), lastModified }));
}
