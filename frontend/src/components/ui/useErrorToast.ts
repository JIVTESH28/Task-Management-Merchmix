import { useCallback } from "react";
import { ApiError } from "@/api/client";
import { useToast } from "./Toast";

/** True when sending the same request again could work: no answer, or a fault on the server. */
const mayWorkLater = (error: unknown) => !(error instanceof ApiError) || error.status === 0 || error.status >= 500;

/** Returns a function that reports a failed save, with a "Try again" button when that could help. */
export function useErrorToast() {
  const toast = useToast();
  return useCallback((title: string, error: unknown, retry?: () => void) => {
    // An ended session already leads to the login page, which explains it.
    if (error instanceof ApiError && error.status === 401) return;
    toast({
      title,
      text: error instanceof ApiError ? error.message : "Something went wrong.",
      kind: "error",
      action: retry && mayWorkLater(error) ? { label: "Try again", onClick: retry } : undefined,
    });
  }, [toast]);
}
