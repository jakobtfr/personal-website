import rss from "@astrojs/rss";
import { getCollection } from "astro:content";

import { sortByDateDesc } from "@/lib/date";
import { sitePath } from "@/lib/paths";

export async function GET(context: { site: URL }) {
  const posts = sortByDateDesc(
    await getCollection("posts", ({ data }) => !data.draft),
  );

  return rss({
    title: "Jakob Friedrich",
    description: "Technical writing and notes by Jakob Friedrich.",
    site: new URL(sitePath("/"), context.site),
    items: posts.map((post) => ({
      title: post.data.title,
      description: post.data.description,
      pubDate: post.data.date,
      link: sitePath(`/posts/${post.id}/`),
    })),
  });
}
