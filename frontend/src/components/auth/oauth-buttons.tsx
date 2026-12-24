"use client";

import { useI18n } from "@/i18n/provider";
import { buttonStyles } from "@/components/ui";

const enabled = (process.env.NEXT_PUBLIC_OAUTH_PROVIDERS ?? "")
  .split(",")
  .map((s) => s.trim())
  .filter(Boolean);

function GoogleIcon() {
  return (
    <svg viewBox="0 0 24 24" className="size-5" aria-hidden>
      <path
        fill="#EA4335"
        d="M12 10.2v3.9h5.5c-.2 1.3-1.6 3.8-5.5 3.8-3.3 0-6-2.7-6-6.1s2.7-6.1 6-6.1c1.9 0 3.1.8 3.8 1.5l2.6-2.5C16.8 3.2 14.6 2.2 12 2.2 6.6 2.2 2.2 6.6 2.2 12s4.4 9.8 9.8 9.8c5.7 0 9.4-4 9.4-9.6 0-.6-.1-1.1-.2-1.6H12z"
      />
    </svg>
  );
}
function AppleIcon() {
  return (
    <svg viewBox="0 0 24 24" className="size-5" fill="currentColor" aria-hidden>
      <path d="M16.4 12.6c0-2.4 2-3.6 2.1-3.7-1.1-1.7-2.9-1.9-3.5-1.9-1.5-.2-2.9.9-3.7.9-.8 0-1.9-.9-3.2-.8-1.6 0-3.1 1-4 2.4-1.7 3-.4 7.4 1.2 9.8.8 1.2 1.8 2.5 3 2.4 1.2 0 1.7-.8 3.2-.8s1.9.8 3.2.8c1.3 0 2.1-1.2 2.9-2.4.9-1.4 1.3-2.7 1.3-2.8-.1 0-2.5-1-2.5-3.9zM14 5.5c.7-.8 1.1-1.9 1-3-1 0-2.1.7-2.8 1.5-.6.7-1.2 1.8-1 2.9 1.1.1 2.1-.6 2.8-1.4z" />
    </svg>
  );
}

/**
 * External login buttons. Shown only for providers the backend reports as enabled;
 * the redirect flow and provider secrets live entirely on the server.
 */
export function OAuthButtons() {
  const { m } = useI18n();
  if (!enabled.length) return null;
  return (
    <div className="mt-6 flex flex-col gap-3">
      <div className="flex items-center gap-3 text-xs text-ink-subtle">
        <span className="h-px flex-1 bg-line" />
        {m.auth.continueWith}
        <span className="h-px flex-1 bg-line" />
      </div>
      {enabled.includes("google") && (
        // Full-page navigation to the backend-owned OAuth start endpoint (not a Next.js route).
        <a className={buttonStyles({ variant: "secondary", block: true })} href="/api/v1/auth/oauth/google/start">
          <GoogleIcon /> {m.auth.google}
        </a>
      )}
      {enabled.includes("apple") && (
        <a className={buttonStyles({ variant: "inverse", block: true })} href="/api/v1/auth/oauth/apple/start">
          <AppleIcon /> {m.auth.apple}
        </a>
      )}
    </div>
  );
}
