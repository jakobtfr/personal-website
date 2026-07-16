import { describe, expect, it } from "vitest";

import { markdownFooter, markdownResponse, readingTime } from "./markdown";

describe("readingTime", () => {
  it("returns at least one minute", () => {
    expect(readingTime("A short note.")).toBe(1);
  });

  it("rounds reading time up", () => {
    expect(
      readingTime(Array.from({ length: 201 }, () => "word").join(" ")),
    ).toBe(2);
  });
});

describe("markdownResponse", () => {
  it("serves markdown inline with a filename", async () => {
    const response = markdownResponse("# Hello", "index.md");

    expect(response.headers.get("Content-Type")).toBe(
      "text/markdown; charset=utf-8",
    );
    expect(response.headers.get("Content-Disposition")).toBe(
      'inline; filename="index.md"',
    );
    expect(await response.text()).toBe("# Hello\n");
  });
});

describe("markdownFooter", () => {
  it("identifies the markdown-only site and links to the full experience", () => {
    expect(markdownFooter()).toContain("markdown-only version");
    expect(markdownFooter()).toContain(
      "[full website](https://jakobtfr.github.io/personal-website/)",
    );
  });
});
