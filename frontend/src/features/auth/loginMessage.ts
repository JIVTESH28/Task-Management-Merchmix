import { ApiError } from "@/api/client";

const BY_CODE: Record<string, string> = {
  invalid_credentials: "The email or password is not correct. Check both and try again.",
  invalid_code: "That code is wrong, already used or expired. Check it, or go back to get a new one.",
};

/** Turns seconds into words, rounded up: "40 seconds" or "5 minutes". */
function inWords(seconds: number): string {
  const [count, unit] = seconds < 60 ? [seconds, "second"] : [Math.ceil(seconds / 60), "minute"];
  return `${count} ${unit}${count === 1 ? "" : "s"}`;
}

/** Says in plain words why signing in failed. */
export function loginMessage(error: unknown): string {
  if (!(error instanceof ApiError)) return "Something went wrong. Try again.";
  if (error.status !== 429) return BY_CODE[error.code] ?? error.message;
  const wait = error.retryAfterSeconds ? inWords(error.retryAfterSeconds) : "a few minutes";
  return `Too many failed tries. Wait ${wait}, then try again.`;
}
