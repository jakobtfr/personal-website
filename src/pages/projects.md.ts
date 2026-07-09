import { getCollection } from "astro:content";

import { sortByDateDesc } from "@/lib/date";
import { markdownFooter, markdownResponse } from "@/lib/markdown";
import { markdownPath } from "@/lib/paths";

export async function GET() {
  const projects = sortByDateDesc(await getCollection("projects"));
  const entries = projects.flatMap((project) => [
    `## [${project.data.title}](${markdownPath(`/projects/${project.id}/`)})`,
    "",
    project.data.description,
    "",
  ]);

  return markdownResponse(
    ["# Projects", "", ...entries, markdownFooter()].join("\n"),
    "projects.md",
  );
}
