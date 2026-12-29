import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { Dialog, Dropdown, useToast } from "@/components/ui";
import { CodeStep } from "@/features/auth/CodeStep";
import { Board } from "@/features/board/Board";
import { NotificationBell } from "@/features/notifications/NotificationBell";
import { json, makeTask, Providers, STATUSES } from "./fakes";
import { trackLeaks } from "./leaks";

let leaks: ReturnType<typeof trackLeaks>;

beforeEach(async () => {
  // React and user-event add permanent document listeners on first use, so that happens before counting.
  const view = render(<Providers><button>warm up</button></Providers>);
  await userEvent.click(screen.getByText("warm up"));
  view.unmount();
  leaks = trackLeaks();
});

afterEach(() => leaks.restore());

/** Waits for zero-delay timers, then expects nothing new to be left. */
const expectNothingLeft = (before: string[]) =>
  vi.waitFor(() => expect(leaks.active()).toEqual(before), { timeout: 2000 });

test("an open dropdown removes its scroll and resize listeners", async () => {
  const before = leaks.active();
  const view = render(<Providers><Dropdown label="Kind" value="a" options={[{ value: "a", label: "A" }]} onChange={vi.fn()} /></Providers>);
  await userEvent.click(screen.getByRole("button", { name: "Kind: A" }));
  expect(leaks.active().some((entry) => entry.startsWith("window resize"))).toBe(true);
  view.unmount();
  await expectNothingLeft(before);
});

test("an open dialog leaves nothing and gives focus back", async () => {
  const before = leaks.active();
  render(<button>opener</button>);
  screen.getByText("opener").focus();
  const view = render(<Providers><Dialog open title="Hello" onClose={vi.fn()}><button>inside</button></Dialog></Providers>);
  screen.getByText("inside").focus();
  view.unmount();
  expect(screen.getByText("opener")).toHaveFocus();
  await expectNothingLeft(before);
});

test("a pop-up on screen clears its timer", async () => {
  /** Shows a pop-up when pressed. */
  function Trigger() {
    const toast = useToast();
    return <button onClick={() => toast({ title: "Saved" })}>go</button>;
  }
  const before = leaks.active();
  const view = render(<Providers><Trigger /></Providers>);
  await userEvent.click(screen.getByText("go"));
  expect(screen.getByText("Saved")).toBeInTheDocument();
  view.unmount();
  await expectNothingLeft(before);
});

test("the bell stops polling", async () => {
  vi.stubGlobal("fetch", vi.fn(async () => json({ notifications: [], unread_count: 0 })));
  const before = leaks.active();
  const view = render(<Providers><NotificationBell /></Providers>);
  await screen.findByText("Nothing new.");
  view.unmount();
  // The query library keeps unused data for 5 minutes with one timer of its own.
  await vi.waitFor(() => expect(leaks.active().filter((entry) => !entry.startsWith("timeout"))).toEqual(before));
});

test("the code countdown stops", async () => {
  const before = leaks.active();
  const challenge = { login_challenge_id: "c", expires_in_seconds: 300, message: "" };
  const view = render(<Providers><CodeStep email="a@b.c" challenge={challenge} onSignedIn={vi.fn()} onBack={vi.fn()} /></Providers>);
  expect(leaks.active().some((entry) => entry.startsWith("interval"))).toBe(true);
  view.unmount();
  await expectNothingLeft(before);
});

test("a drag that is cut off halfway removes its listeners", async () => {
  vi.stubGlobal("fetch", vi.fn(async () => json({ statuses: STATUSES })));
  const before = leaks.active();
  const client = createQueryClient();
  const view = render(<Providers client={client}><Board tasks={[makeTask("a"), makeTask("b")]} statuses={STATUSES} canEdit={false} onMove={vi.fn()} /></Providers>);
  const [card] = screen.getAllByTestId("card");
  await act(async () => {
    fireEvent.mouseDown(card, { clientX: 10, clientY: 10, button: 0 });
    fireEvent.mouseMove(document, { clientX: 60, clientY: 60 });
  });
  expect(leaks.active().some((entry) => entry.startsWith("document mousemove"))).toBe(true);
  view.unmount();
  // Unused data is kept for 5 minutes on purpose. Clearing it stops the timer, so any other one still shows.
  client.clear();
  await expectNothingLeft(before);
});
