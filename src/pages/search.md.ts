import { markdownFooter, markdownResponse } from "@/lib/markdown";
import { markdownPath } from "@/lib/paths";

export function GET() {
  return markdownResponse(
    [
      "# Search",
      "",
      `Browse the [posts](${markdownPath(
        "/posts/",
      )}) and [projects](${markdownPath("/projects/")}) indexes.`,
      "",
      markdownFooter(),
    ].join("\n"),
    "search.md",
  );
}
