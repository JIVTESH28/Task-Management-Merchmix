import { render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { json, Providers, STATUSES } from "@/test/fakes";
import { DueDate } from "./DueDate";

test("only open tasks are marked overdue, also with an added status that counts as done", async () => {
  const shipped = { key: "shipped", name: "Shipped", category: "done", position: 5, built_in: false };
  vi.stubGlobal("fetch", vi.fn(async () => json({ statuses: [...STATUSES, shipped] })));
  render(<Providers>{["in_review", "done", "shipped"].map((status) => <DueDate key={status} task={{ status, due_date: "2020-01-01" }} />)}</Providers>);
  expect(await screen.findAllByText("Overdue")).toHaveLength(1);
  expect(screen.getAllByText("1 Jan 2020")).toHaveLength(3);
});
