import { expect, test } from "vitest";
import { formatClock, formatMinutes, parseDuration } from "./duration";

test.each([[0, "0m"], [59, "59m"], [60, "1h 00m"], [125, "2h 05m"], [1440, "24h 00m"]])(
  "writes %i minutes as %s", (minutes, text) => expect(formatMinutes(minutes)).toBe(text),
);

test.each([
  ["2026-12-31T23:30:00Z", "0:00:00"], ["2027-01-01T00:35:09Z", "1:05:09"],
  ["2026-12-31T23:29:00Z", "0:00:00"], ["2027-01-02T00:00:00Z", "12:00:00"],
])("shows the clock at %s as %s", (now, text) => expect(formatClock("2026-12-31T23:30:00Z", Date.parse(now))).toBe(text));

test.each([["1", "30", 90], ["", "5", 5], ["24", "", 1440], ["24", "1", null], ["", "", null], ["-1", "0", null], ["1.5", "0", null]])(
  "reads %s hours and %s minutes as %s", (hours, minutes, total) => expect(parseDuration(hours, minutes)).toBe(total),
);
