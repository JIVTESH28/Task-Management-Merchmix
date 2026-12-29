const BASE_URL = import.meta.env.VITE_API_URL ?? "http://localhost:8080";
const TIMEOUT_MS = 15_000;

/** An error response from the API. Status 0 means no usable answer: code `network` or `timeout`. */
export class ApiError extends Error {
  constructor(readonly status: number, readonly code: string, message: string, readonly retryAfterSeconds?: number) {
    super(message);
    this.name = "ApiError";
  }
}

export interface Call {
  method: string;
  path: string;
  body?: unknown;
  signal?: AbortSignal;
  token?: string | null;
  /** Sends and stores the refresh cookie. Only for the auth routes that need it. */
  withCookie?: boolean;
}

/** Reads a Retry-After header given in seconds. Returns undefined when it is missing or not a number. */
function readRetryAfter(response: Response): number | undefined {
  const seconds = Number.parseInt(response.headers.get("Retry-After") ?? "", 10);
  return seconds > 0 ? seconds : undefined;
}

/** Parses a JSON body. Returns null when it is malformed. */
async function readJson(response: Response) {
  const text = await response.text();
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/** Turns a response into its parsed body, or throws ApiError. */
async function unwrap<T>(response: Response): Promise<T> {
  if (response.status === 204) return undefined as T;
  const data = await readJson(response);
  if (response.ok && data !== null) return data as T;
  if (response.ok) throw new ApiError(response.status, "bad_response", "The server sent an answer we could not read. Try again.");
  const { code = "internal", message = "Something went wrong. Try again." } = data?.error ?? {};
  throw new ApiError(response.status, code, message, readRetryAfter(response));
}

/**
 * Sends one JSON request and returns the parsed body, or undefined for 204.
 * Throws ApiError, or the caller's own abort error when `signal` cancels the request.
 */
export async function send<T>({ method, path, body, signal, token, withCookie }: Call): Promise<T> {
  const timeout = new AbortController();
  const timer = setTimeout(() => timeout.abort(), TIMEOUT_MS);
  try {
    return await unwrap<T>(await fetch(BASE_URL + path, {
      method,
      headers: {
        ...(body !== undefined && { "Content-Type": "application/json" }),
        ...(token && { Authorization: `Bearer ${token}` }),
      },
      body: body === undefined ? undefined : JSON.stringify(body),
      credentials: withCookie ? "include" : "omit",
      signal: signal ? AbortSignal.any([signal, timeout.signal]) : timeout.signal,
    }));
  } catch (error) {
    if (signal?.aborted || error instanceof ApiError) throw error;
    if (timeout.signal.aborted) throw new ApiError(0, "timeout", "The server took too long to answer. Try again.");
    throw new ApiError(0, "network", "The server did not respond. Check your connection and try again.");
  } finally {
    clearTimeout(timer);
  }
}
