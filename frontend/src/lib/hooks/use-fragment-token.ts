"use client";

import { useSyncExternalStore } from "react";

/**
 * Account emails link to `/auth/<page>#token=…`: the fragment never reaches servers, proxies or
 * analytics. The token is read once, then removed from the address bar and history entry so it
 * cannot leak through copying the URL or a later Referer.
 */
let captured: { path: string; token: string | null } | null = null;

function read(): string | null {
  const path = window.location.pathname;
  const fromHash = new URLSearchParams(window.location.hash.slice(1)).get("token");
  if (fromHash) {
    captured = { path, token: fromHash };
    window.history.replaceState(window.history.state, "", path + window.location.search);
  } else if (captured?.path !== path) {
    captured = { path, token: null };
  }
  return captured.token;
}

const subscribe = () => () => {};

/** `undefined` while rendering on the server, then the token or `null` when absent. */
export function useFragmentToken(): string | null | undefined {
  return useSyncExternalStore(subscribe, read, () => undefined);
}
