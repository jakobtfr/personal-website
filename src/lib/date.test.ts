import { describe, expect, it } from "vitest";

import { formatDate, sortByDateDesc } from "./date";

describe("formatDate", () => {
  it("formats dates in a stable UTC form", () => {
    expect(formatDate(new Date("2026-07-08T21:00:00.000Z"))).toBe(
      "08 Jul 2026",
    );
  });
});

describe("sortByDateDesc", () => {
  it("sorts content entries newest first without mutating input", () => {
    const older = { data: { date: new Date("2025-01-01") } };
    const newer = { data: { date: new Date("2026-01-01") } };
    const entries = [older, newer] as const;

    expect(sortByDateDesc(entries)).toEqual([newer, older]);
    expect(entries).toEqual([older, newer]);
  });
});
