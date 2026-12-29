import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { ApiError } from "@/api/client";
import { Providers } from "@/test/fakes";
import { Dropdown, ErrorBoundary, useErrorToast, useSubmit, useToast, type ToastOptions } from ".";

/** Shows one pop-up for each button. */
function Buttons({ toasts }: { toasts: ToastOptions[] }) {
  const toast = useToast();
  return toasts.map((options, index) => <button key={index} onClick={() => toast(options)}>show {index}</button>);
}

test("the dropdown works by keyboard", async () => {
  const onChange = vi.fn();
  const options = [{ value: 1, label: "One" }, { value: 2, label: "Two" }, { value: 3, label: "Three" }];
  render(<Dropdown label="Number" value={1} options={options} onChange={onChange} />);
  await userEvent.tab();
  await userEvent.keyboard("{ArrowDown}{ArrowDown}");
  expect(screen.getByRole("option", { name: "Two" })).toHaveFocus();
  await userEvent.keyboard("t{Enter}");
  expect(onChange).toHaveBeenCalledExactlyOnceWith(3);
  expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
  expect(screen.getByRole("button")).toHaveFocus();
});

test("two clicks in the same moment run the action once", async () => {
  const action = vi.fn(() => new Promise<void>(() => {}));
  /** A button without a busy state, so only the guard is tested. */
  function Save() {
    const { submit } = useSubmit(action);
    return <button onClick={() => { void submit(); void submit(); }}>save</button>;
  }
  render(<Save />);
  await userEvent.dblClick(screen.getByText("save"));
  expect(action).toHaveBeenCalledOnce();
});

test("a new pop-up replaces the last one, and an error sits next to it", async () => {
  render(<Providers><Buttons toasts={[{ title: "First" }, { title: "Second" }, { title: "Broken", kind: "error" }]} /></Providers>);
  for (const index of [0, 1, 2]) await userEvent.click(screen.getByText(`show ${index}`));
  expect(screen.queryByText("First")).not.toBeInTheDocument();
  expect(screen.getByText("Second")).toBeInTheDocument();
  expect(screen.getByText("Broken")).toBeInTheDocument();
});

test("opening another page clears its pop-ups but keeps new notifications", async () => {
  const content = <Buttons toasts={[{ title: "Not allowed", kind: "error", keep: true }, { title: "News", acrossPages: true }]} />;
  const view = render(<Providers page="my-tasks">{content}</Providers>);
  await userEvent.click(screen.getByText("show 0"));
  await userEvent.click(screen.getByText("show 1"));
  view.rerender(<Providers page="boards">{content}</Providers>);
  expect(screen.queryByText("Not allowed")).not.toBeInTheDocument();
  expect(screen.getByText("News")).toBeInTheDocument();
});

test("a failed save offers Try again only when that can help", async () => {
  const retry = vi.fn();
  /** Reports a failure with the given status. */
  function Fail({ status }: { status: number }) {
    const showError = useErrorToast();
    return <button onClick={() => showError("Not saved", new ApiError(status, "x", "Reason"), retry)}>fail {status}</button>;
  }
  render(<Providers><Fail status={403} /><Fail status={503} /></Providers>);
  await userEvent.click(screen.getByText("fail 403"));
  expect(screen.queryByRole("button", { name: "Try again" })).not.toBeInTheDocument();
  await userEvent.click(screen.getByText("fail 503"));
  await userEvent.click(screen.getByRole("button", { name: "Try again" }));
  expect(retry).toHaveBeenCalledOnce();
  expect(screen.queryByText("Not saved")).not.toBeInTheDocument();
});

test("a crashed page shows a reload button and recovers when the address changes", () => {
  const quiet = vi.spyOn(console, "error").mockImplementation(() => {});
  /** Always throws. */
  const Broken = () => { throw new Error("boom"); };
  const view = render(<ErrorBoundary resetKey="/a"><Broken /></ErrorBoundary>);
  expect(screen.getByRole("button", { name: "Reload" })).toBeInTheDocument();
  view.rerender(<ErrorBoundary resetKey="/b"><p>fine</p></ErrorBoundary>);
  expect(screen.getByText("fine")).toBeInTheDocument();
  quiet.mockRestore();
});
