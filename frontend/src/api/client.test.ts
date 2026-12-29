import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { failure, json, makeSession } from "@/test/fakes";
import { listenToSession, refreshSession, request, setSession } from "./client";

const fetchMock = vi.fn<typeof fetch>();
const onEnded = vi.fn();
const onRefreshed = vi.fn();
let stopListening = () => {};

beforeEach(() => {
  vi.stubGlobal("fetch", fetchMock);
  setSession(makeSession());
  stopListening = listenToSession({ onEnded, onRefreshed });
});

afterEach(() => {
  stopListening();
  setSession(null);
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.resetAllMocks();
});

/** Reads the bearer token a mocked call was sent with. */
const tokenOf = (init?: RequestInit) => (init?.headers as Record<string, string>).Authorization;

/** Counts the calls to the refresh route. */
const refreshes = () => fetchMock.mock.calls.filter(([url]) => String(url).endsWith("/auth/refresh")).length;

/** Answers like a server on which only the `valid` token works. */
const serverAccepting = (valid: string, refresh: () => Response | Promise<Response>) => fetchMock.mockImplementation(async (url, init) => {
  if (String(url).endsWith("/auth/refresh")) return refresh();
  return tokenOf(init) === `Bearer ${valid}` ? json({ ok: true }) : failure(401, "unauthorized");
});

/** Answers like a server that never replies, but notices a cancelled request. */
const silentServer = () => fetchMock.mockImplementation((_url, init) => new Promise((_resolve, reject) => {
  init!.signal!.addEventListener("abort", () => reject(init!.signal!.reason));
}));

test("five requests that fail together share one refresh and are repeated once", async () => {
  serverAccepting("token-2", () => json(makeSession("u1", "token-2")));
  const answers = await Promise.all(Array.from({ length: 5 }, () => request("GET", "/tasks")));
  expect(answers).toEqual(Array(5).fill({ ok: true }));
  expect(refreshes()).toBe(1);
  expect(fetchMock).toHaveBeenCalledTimes(11);
  expect(onRefreshed).toHaveBeenCalledOnce();
  expect(onEnded).not.toHaveBeenCalled();
});

test("a refused refresh ends the session once and does not loop", async () => {
  serverAccepting("never", () => failure(401, "unauthorized"));
  const results = await Promise.allSettled([request("GET", "/a"), request("GET", "/b"), request("GET", "/c")]);
  expect(results.every(({ status }) => status === "rejected")).toBe(true);
  expect(refreshes()).toBe(1);
  expect(onEnded).toHaveBeenCalledOnce();
});

test("a request that still gets a 401 after the refresh is not repeated again", async () => {
  serverAccepting("never", () => json(makeSession("u1", "token-2")));
  await expect(request("GET", "/tasks")).rejects.toMatchObject({ status: 401 });
  expect(fetchMock).toHaveBeenCalledTimes(3);
});

test.each([["a network error", () => Promise.reject(new TypeError("down"))], ["a 503", () => failure(503, "unavailable")]])(
  "%s during the refresh keeps the person signed in", async (_name, refresh) => {
    serverAccepting("never", refresh);
    await expect(request("GET", "/tasks")).rejects.toBeInstanceOf(Error);
    expect(onEnded).not.toHaveBeenCalled();
  });

test("a request is not repeated when the cookie now belongs to someone else", async () => {
  serverAccepting("token-2", () => json(makeSession("u2", "token-2")));
  await expect(request("POST", "/tasks", {})).rejects.toMatchObject({ status: 401 });
  expect(fetchMock).toHaveBeenCalledTimes(2);
});

test("signing out during a refresh throws its answer away", async () => {
  let answer = (_: Response) => {};
  fetchMock.mockReturnValue(new Promise((resolve) => { answer = resolve; }));
  const refresh = refreshSession();
  setSession(null);
  answer(json(makeSession("u1", "token-2")));
  await expect(refresh).rejects.toMatchObject({ status: 401 });
  expect(onRefreshed).not.toHaveBeenCalled();
});

test("only the refresh route sends cookies", async () => {
  serverAccepting("token-2", () => json(makeSession("u1", "token-2")));
  await request("GET", "/tasks");
  for (const [url, init] of fetchMock.mock.calls) {
    expect(init?.credentials).toBe(String(url).endsWith("/auth/refresh") ? "include" : "omit");
  }
});

test("a server that never answers gives a timeout after 15 seconds", async () => {
  vi.useFakeTimers();
  silentServer();
  const result = expect(request("GET", "/tasks")).rejects.toMatchObject({ status: 0, code: "timeout" });
  await vi.advanceTimersByTimeAsync(15_000);
  await result;
  expect(vi.getTimerCount()).toBe(0);
});

test("a cancelled request is passed on as cancelled, not as an API error", async () => {
  silentServer();
  const cancel = new AbortController();
  const result = request("GET", "/tasks", undefined, cancel.signal);
  cancel.abort();
  await expect(result).rejects.toMatchObject({ name: "AbortError" });
});

test("no connection, 429 with a wait time, 403, 404 and malformed JSON", async () => {
  fetchMock.mockRejectedValueOnce(new TypeError("down"));
  await expect(request("GET", "/x")).rejects.toMatchObject({ status: 0, code: "network" });
  fetchMock.mockResolvedValueOnce(failure(429, "rate_limited", { "Retry-After": "120" }));
  await expect(request("GET", "/x")).rejects.toMatchObject({ status: 429, retryAfterSeconds: 120 });
  fetchMock.mockResolvedValueOnce(failure(403, "forbidden"));
  await expect(request("GET", "/x")).rejects.toMatchObject({ status: 403, message: "Failed with forbidden" });
  fetchMock.mockResolvedValueOnce(failure(404, "not_found"));
  await expect(request("GET", "/x")).rejects.toMatchObject({ status: 404 });
  fetchMock.mockResolvedValueOnce(new Response("<html>", { status: 200 }));
  await expect(request("GET", "/x")).rejects.toMatchObject({ code: "bad_response" });
});
