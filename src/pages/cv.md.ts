import { markdownFooter, markdownResponse } from "@/lib/markdown";

export function GET() {
  return markdownResponse(
    [
      "# CV",
      "",
      "Software engineer focused on developer tools, AI-assisted workflows, and maintainable web systems.",
      "",
      "## Selected work areas",
      "",
      "- Product and platform engineering",
      "- Developer tooling",
      "- AI-assisted software work",
      "",
      markdownFooter(),
    ].join("\n"),
    "cv.md",
  );
}
