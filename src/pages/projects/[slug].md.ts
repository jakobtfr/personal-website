import type { CollectionEntry } from "astro:content";
import { getCollection } from "astro:content";
import type { APIRoute, GetStaticPaths } from "astro";

import { formatDate } from "@/lib/date";
import { markdownFooter, markdownResponse } from "@/lib/markdown";

type Props = {
  project: CollectionEntry<"projects">;
};

export const getStaticPaths: GetStaticPaths = async () => {
  const projects = await getCollection("projects");

  return projects.map((project) => ({
    params: { slug: project.id },
    props: { project },
  }));
};

export const GET: APIRoute = ({ props }) => {
  const { project } = props as Props;

  return markdownResponse(
    [
      `# ${project.data.title}`,
      "",
      project.data.description,
      "",
      `Updated: ${formatDate(project.data.date)}`,
      `Status: ${project.data.status}`,
      `Stack: ${project.data.stack.join(", ")}`,
      "",
      project.body ?? "",
      "",
      markdownFooter(),
    ].join("\n"),
    `${project.id}.md`,
  );
};
