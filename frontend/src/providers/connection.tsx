"use client";

import { WifiOff } from "lucide-react";
import { useEffect, useState, useSyncExternalStore } from "react";
import { useI18n } from "@/i18n/provider";

const subscribe = (cb: () => void) => {
  window.addEventListener("online", cb);
  window.addEventListener("offline", cb);
  return () => {
    window.removeEventListener("online", cb);
    window.removeEventListener("offline", cb);
  };
};

export function useOnline() {
  return useSyncExternalStore(
    subscribe,
    () => navigator.onLine,
    () => true,
  );
}

/** Global connection banner. Announces going offline and coming back online. */
export function ConnectionBanner() {
  const online = useOnline();
  const { m } = useI18n();
  const [recovered, setRecovered] = useState(false);
  useEffect(() => {
    let t: ReturnType<typeof setTimeout> | undefined;
    const onOnline = () => {
      setRecovered(true);
      clearTimeout(t);
      t = setTimeout(() => setRecovered(false), 3000);
    };
    const onOffline = () => setRecovered(false);
    window.addEventListener("online", onOnline);
    window.addEventListener("offline", onOffline);
    return () => {
      clearTimeout(t);
      window.removeEventListener("online", onOnline);
      window.removeEventListener("offline", onOffline);
    };
  }, []);
  return (
    <div aria-live="polite" className="pointer-events-none fixed inset-x-0 top-2 z-50 flex justify-center px-4">
      {!online && (
        <p className="pointer-events-auto flex items-center gap-2 rounded-pill bg-ink px-4 py-2 text-sm font-semibold text-ink-inverse shadow-lg">
          <WifiOff className="size-4" aria-hidden /> {m.errors.offline}
        </p>
      )}
      {online && recovered && <p className="rounded-pill bg-success px-4 py-2 text-sm font-semibold text-ink-inverse shadow-lg">{m.errors.backOnline}</p>}
    </div>
  );
}
