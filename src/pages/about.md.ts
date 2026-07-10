import { markdownFooter, markdownResponse } from "@/lib/markdown";

export function GET() {
  return markdownResponse(
    [
      "# About",
      "",
      "Hi, I'm Jakob. I am currently doing my Bachelor's in computer science at TUM, focusing mostly on databases, systems engineering, and machine learning.",
      "",
      "This site is a home for selected work, technical notes, and small experiments.",
      "",
      markdownFooter(),
    ].join("\n"),
    "about.md",
  );
}
