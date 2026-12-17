import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  /* config options here */
  cacheComponents: true,
  partialPrefetching: true,
  // Modern formats. 75 is the default quality; 85 is used by the install screenshots (components/install/ShotLink.tsx).
  // 480 is added to the default widths so a 480px photo is not served at 640 (see the streetlight Scene on Home).
  images: { formats: ["image/avif", "image/webp"], qualities: [75, 85], deviceSizes: [480, 640, 750, 828, 1080, 1200, 1920, 2048, 3840] },
  // Inline the small Tailwind stylesheet so it no longer blocks first paint.
  experimental: { inlineCss: true },
  // pukaar.vercel.app/basecamp is the short package-source link for Basecamp. It serves the manifest kept in the repo.
  async rewrites() {
    return [
      {
        source: "/basecamp",
        destination: "https://raw.githubusercontent.com/adysingh5711/pukaar/main/public/install/logos-repo.json",
      },
    ];
  },
  // Safe defaults only. No CSP: a strict one can break Vercel's analytics scripts and Next inline scripts.
  async headers() {
    return [
      {
        source: "/:path*",
        headers: [
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Permissions-Policy", value: "camera=(), microphone=(), geolocation=(), payment=(), interest-cohort=()" },
        ],
      },
    ];
  },
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
