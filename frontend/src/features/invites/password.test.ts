import { describe, expect, it } from "vitest";
import { checkPasswords } from "./password";

describe("checkPasswords", () => {
  it.each([[9, false], [10, true], [128, true], [129, false]])("checks a password of %i characters", (length, ok) => {
    const password = "a".repeat(length);
    expect(checkPasswords(password, password).password === undefined).toBe(ok);
  });
  it("asks for matching passwords", () => {
    expect(checkPasswords("long enough 1", "long enough 2")).toEqual({ confirm: "The passwords do not match." });
  });
});
