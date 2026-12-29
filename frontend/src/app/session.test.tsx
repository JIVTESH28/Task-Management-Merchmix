import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { failure, json, makeSession, Providers } from "@/test/fakes";
import { SessionProvider, useSession } from "./session";

const fetchMock = vi.fn<typeof fetch>();
let channels: FakeChannel[] = [];

/** A broadcast channel that delivers at once to the others, as separate tabs would see it. */
class FakeChannel {
  onmessage: (() => void) | null = null;
  /** Joins the open channels. */
  constructor() { channels.push(this); }
  /** Delivers to every other open channel. */
  postMessage() { channels.forEach((other) => other !== this && other.onmessage?.()); }
  /** Stops receiving. */
  close() { channels = channels.filter((other) => other !== this); }
}

/** Shows the session state and signs out when pressed. */
function Probe({ name }: { name: string }) {
  const { user, exit, signOut } = useSession();
  return <button onClick={() => void signOut()}>{name}: {user?.id ?? exit}</button>;
}

/** Builds one "tab" with its own provider. */
const tab = (name: string) => <Providers><SessionProvider><Probe name={name} /></SessionProvider></Providers>;

beforeEach(() => {
  channels = [];
  vi.stubGlobal("fetch", fetchMock);
  vi.stubGlobal("BroadcastChannel", FakeChannel);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetAllMocks();
});

/** Answers the refresh and logout routes. */
const answer = (refresh: () => Promise<Response>, logout: () => Promise<Response>) =>
  fetchMock.mockImplementation((url) => (String(url).endsWith("/auth/refresh") ? refresh() : logout()));

test("a reload restores the session with one refresh and stores no token", async () => {
  answer(async () => json(makeSession()), async () => new Response(null, { status: 204 }));
  render(tab("A"));
  expect(screen.getByRole("status", { name: "Opening Taskboard" })).toBeInTheDocument();
  expect(await screen.findByText("A: u1")).toBeInTheDocument();
  expect(fetchMock).toHaveBeenCalledOnce();
  expect(sessionStorage).toHaveLength(0);
  expect(localStorage).toHaveLength(0);
});

test("signing out tells the other tabs, and the channel is closed", async () => {
  answer(async () => json(makeSession()), async () => new Response(null, { status: 204 }));
  const otherTab = new FakeChannel();
  otherTab.onmessage = vi.fn();
  const view = render(tab("A"));
  await userEvent.click(await screen.findByText("A: u1"));
  expect(await screen.findByText("A: signed_out")).toBeInTheDocument();
  expect(otherTab.onmessage).toHaveBeenCalledOnce();
  view.unmount();
  expect(channels).toEqual([otherTab]);
});

test("signing out in another tab signs out this one", async () => {
  answer(async () => json(makeSession()), async () => json({}));
  render(tab("A"));
  await screen.findByText("A: u1");
  act(() => new FakeChannel().postMessage());
  expect(screen.getByText("A: signed_out")).toBeInTheDocument();
});

test("a failed sign-out still clears this browser and says so", async () => {
  answer(async () => json(makeSession()), async () => failure(503, "unavailable"));
  render(tab("A"));
  await userEvent.click(await screen.findByText("A: u1"));
  expect(await screen.findByText("A: signed_out_here")).toBeInTheDocument();
});

test("a server that is down at load does not count as signed out", async () => {
  answer(() => Promise.reject(new TypeError("down")), async () => json({}));
  render(tab("A"));
  expect(await screen.findByText("A: unknown")).toBeInTheDocument();
});
