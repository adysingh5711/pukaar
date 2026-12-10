import { readFile } from "node:fs/promises";
import { join } from "node:path";

// The brand bell as a data URI, for next/og images. Read once at build time.
export async function logoDataUri() {
  const svg = await readFile(join(process.cwd(), "public/brand/pukaar-logo-color.svg"));
  return `data:image/svg+xml;base64,${svg.toString("base64")}`;
}
