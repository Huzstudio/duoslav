"use client";
import { useEffect } from "react";
export function OfflineSupport() {
  useEffect(() => {
    if ("serviceWorker" in navigator && process.env.NODE_ENV === "production")
      void navigator.serviceWorker.register("/sw.js", { scope: "/" }).catch(() => {
        /* online lessons remain usable */
      });
  }, []);
  return null;
}
