import { describe, expect, it } from "vitest";

import { isActivePath, sitePath } from "./paths";

describe("sitePath", () => {
  it("prefixes root-relative paths with Astro base URL", () => {
    expect(sitePath("/posts/")).toBe("/posts/");
  });

  it("leaves external and fragment links unchanged", () => {
    expect(sitePath("mailto:test@example.com")).toBe("mailto:test@example.com");
    expect(sitePath("#main-content")).toBe("#main-content");
  });
});

describe("isActivePath", () => {
  it("matches paths independent of trailing slash", () => {
    expect(isActivePath("/posts", "/posts/")).toBe(true);
  });
});
