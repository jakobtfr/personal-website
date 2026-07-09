import { describe, expect, it } from "vitest";

import { isActivePath, markdownPath, sitePath } from "./paths";

describe("sitePath", () => {
  it("prefixes root-relative paths with Astro base URL", () => {
    expect(sitePath("/posts/")).toBe("/posts/");
  });

  it("leaves external and fragment links unchanged", () => {
    expect(sitePath("mailto:test@example.com")).toBe("mailto:test@example.com");
    expect(sitePath("#main-content")).toBe("#main-content");
  });
});

describe("markdownPath", () => {
  it("maps root and nested routes to markdown files", () => {
    expect(markdownPath("/", "/")).toBe("/index.md");
    expect(markdownPath("/about/", "/")).toBe("/about.md");
    expect(markdownPath("/posts/example/", "/")).toBe("/posts/example.md");
  });

  it("preserves a configured deployment base path", () => {
    expect(markdownPath("/", "/portfolio/")).toBe("/portfolio/index.md");
    expect(markdownPath("/portfolio/about/", "/portfolio/")).toBe(
      "/portfolio/about.md",
    );
    expect(markdownPath("/posts/example/", "/portfolio/")).toBe(
      "/portfolio/posts/example.md",
    );
  });
});

describe("isActivePath", () => {
  it("matches paths independent of trailing slash", () => {
    expect(isActivePath("/posts", "/posts/")).toBe(true);
  });
});
