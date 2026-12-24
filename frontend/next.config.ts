import type { NextConfig } from "next";

const fixtures = process.env.NEXT_PUBLIC_API_MODE === "fixtures";
if (fixtures && process.env.NODE_ENV === "production") {
  throw new Error("NEXT_PUBLIC_API_MODE=fixtures is development-only and cannot be used for production builds.");
}

const config: NextConfig = {
  output: "standalone",
  reactStrictMode: true,
  poweredByHeader: false,
  async headers() {
    return [
      {
        source: "/sw.js",
        headers: [
          { key: "Content-Type", value: "application/javascript; charset=utf-8" },
          { key: "Cache-Control", value: "no-cache, no-store, must-revalidate" },
          { key: "Service-Worker-Allowed", value: "/" },
          { key: "Content-Security-Policy", value: "default-src 'self'; script-src 'self'" },
        ],
      },
    ];
  },
  // Backend account emails link to /auth/<page>#token=…; browsers keep the fragment across redirects.
  async redirects() {
    return [
      { source: "/auth/verify-email", destination: "/verify-email", permanent: false },
      { source: "/auth/reset-password", destination: "/reset-password", permanent: false },
    ];
  },
  // In local development the Rust API runs separately; Caddy provides same-origin routing in deployment.
  async rewrites() {
    const target = process.env.DUOSLAV_API_PROXY ?? process.env.LINGO_API_PROXY;
    return target ? [{ source: "/api/v1/:path*", destination: `${target}/api/v1/:path*` }] : [];
  },
};

export default config;
