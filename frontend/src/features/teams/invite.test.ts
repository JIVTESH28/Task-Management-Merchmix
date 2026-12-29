import { describe, expect, it } from "vitest";
import { checkInvite, inviteLink } from "./invite";

describe("invite helpers", () => {
  it("accepts a name and email", () => {
    expect(checkInvite({ full_name: "Eve Moneypenny", email: " eve@example.com " })).toEqual({});
  });
  it("names each wrong field", () => {
    expect(Object.keys(checkInvite({ full_name: " ", email: "eve@example" }))).toEqual(["full_name", "email"]);
  });
  it("puts the token after the hash", () => {
    const url = new URL(inviteLink("abc123", "https://app.example.com"));
    expect([url.pathname, url.search, url.hash]).toEqual(["/invite", "", "#abc123"]);
  });
});
