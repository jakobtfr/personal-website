import { getCollection } from "astro:content";

import { sortByDateDesc } from "@/lib/date";
import { markdownFooter, markdownResponse } from "@/lib/markdown";
import { markdownPath } from "@/lib/paths";

export async function GET() {
  const posts = sortByDateDesc(
    await getCollection("posts", ({ data }) => !data.draft),
  );
  const entries = posts.flatMap((post) => [
    `## [${post.data.title}](${markdownPath(`/posts/${post.id}/`)})`,
    "",
    post.data.description,
    "",
  ]);

  return markdownResponse(
    ["# Posts", "", ...entries, markdownFooter()].join("\n"),
    "posts.md",
  );
}
