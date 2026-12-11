import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  /* config options here */
  cacheComponents: true,
  partialPrefetching: true,
  // Modern formats. 75 is the default quality; 85 is used by the install screenshots (components/install/ShotLink.tsx).
  images: { formats: ["image/avif", "image/webp"], qualities: [75, 85] },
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
