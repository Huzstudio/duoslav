export type ApiErrorCode =
  | "network"
  | "unauthorized"
  | "forbidden"
  | "not_found"
  | "conflict"
  | "validation"
  | "rate_limited"
  | "turnstile_failed"
  | "turnstile_unavailable"
  | "email_not_verified"
  | "server"
  | "not_configured"
  | "expired_token"
  | "registration_unavailable"
  | "activity_unavailable"
  | "nothing_due";

export class ApiError extends Error {
  constructor(
    readonly code: ApiErrorCode,
    message: string,
    readonly status: number,
    readonly requestId: string | null = null,
    readonly fields: Record<string, string> = {},
    private readonly serverRetryable?: boolean,
    /** The backend's own error code, for screens that explain specific rules. */
    readonly detail: string | null = null,
  ) {
    super(message);
    this.name = "ApiError";
  }
  /** Safe to retry with the same operation id. */
  get retryable() {
    if (this.serverRetryable !== undefined) return this.serverRetryable || this.code === "network";
    return this.code === "network" || this.code === "server" || this.code === "rate_limited" || this.code === "turnstile_unavailable";
  }
}

export const isApiError = (e: unknown): e is ApiError => e instanceof ApiError;
