import { describe, expect, it } from "vitest";
import { ApiError } from "@/api/client";
import { hasNoAnswer, isBadPassword, isDeadInvite } from "@/api/invites";

describe("invite errors", () => {
  it.each([
    [0, "network", { dead: false, unsure: true }],
    [0, "timeout", { dead: false, unsure: true }],
    [201, "bad_response", { dead: false, unsure: true }],
    [404, "not_found", { dead: true, unsure: false }],
    [409, "conflict", { dead: true, unsure: false }],
    [429, "rate_limited", { dead: false, unsure: false }],
    [503, "unavailable", { dead: false, unsure: true }],
  ])("sorts %i %s", (status, code, expected) => {
    const error = new ApiError(status, code, "message");
    expect({ dead: isDeadInvite(error), unsure: hasNoAnswer(error) }).toEqual(expected);
  });
  it("tells a refused password from a refused link", () => {
    expect(isBadPassword(new ApiError(400, "validation_error", "message"))).toBe(true);
    expect(isBadPassword(new ApiError(404, "not_found", "message"))).toBe(false);
  });
});
