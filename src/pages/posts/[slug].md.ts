import type { CollectionEntry } from "astro:content";
import { getCollection } from "astro:content";
import type { APIRoute, GetStaticPaths } from "astro";

import { formatDate } from "@/lib/date";
import { markdownFooter, markdownResponse } from "@/lib/markdown";

type Props = {
  post: CollectionEntry<"posts">;
};

export const getStaticPaths: GetStaticPaths = async () => {
  const posts = await getCollection("posts", ({ data }) => !data.draft);

  return posts.map((post) => ({
    params: { slug: post.id },
    props: { post },
  }));
};

export const GET: APIRoute = ({ props }) => {
  const { post } = props as Props;

  return markdownResponse(
    [
      `# ${post.data.title}`,
      "",
      post.data.description,
      "",
      `Published: ${formatDate(post.data.date)}`,
      `Tags: ${post.data.tags.join(", ")}`,
      "",
      post.body ?? "",
      "",
      markdownFooter(),
    ].join("\n"),
    `${post.id}.md`,
  );
};
