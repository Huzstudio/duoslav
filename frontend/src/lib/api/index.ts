import type { ApiClient } from "./client";
import { createHttpClient } from "./http";

export type { ApiClient } from "./client";
export * from "./types";
export { ApiError, isApiError } from "./errors";

/**
 * Fixture mode is resolved at build time. In production builds the condition is
 * statically false, so the development adapter and its data are never bundled,
 * and nothing can fall back to fake success.
 */
export const FIXTURE_MODE = process.env.NODE_ENV !== "production" && process.env.NEXT_PUBLIC_API_MODE === "fixtures";

export async function createApiClient(getLocale: () => string): Promise<ApiClient> {
  if (FIXTURE_MODE) {
    const { createFixtureClient } = await import("@/dev/fixture-client");
    return createFixtureClient(getLocale);
  }
  return createHttpClient(getLocale);
}

export const newOperationId = () =>
  typeof crypto !== "undefined" && "randomUUID" in crypto ? crypto.randomUUID() : `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
