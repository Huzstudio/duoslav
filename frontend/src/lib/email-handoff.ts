"use client";

import { useSyncExternalStore } from "react";

/**
 * Passes an email address between auth pages (e.g. register → verify) through sessionStorage
 * instead of the URL, so it never appears in query strings, access logs or history.
 */
const KEY = "lingo.pending-email";

export function handoffEmail(email: string) {
  try {
    sessionStorage.setItem(KEY, email.trim());
  } catch {
    // Storage unavailable: the next page simply asks for the address again.
  }
}

function read() {
  try {
    return sessionStorage.getItem(KEY) ?? "";
  } catch {
    return "";
  }
}

const subscribe = () => () => {};

export function useHandoffEmail(): string {
  return useSyncExternalStore(subscribe, read, () => "");
}
