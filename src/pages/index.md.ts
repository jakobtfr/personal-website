import { getCollection } from "astro:content";

import { sortByDateDesc } from "@/lib/date";
import { markdownFooter, markdownResponse } from "@/lib/markdown";
import { markdownPath } from "@/lib/paths";

export async function GET() {
  const posts = sortByDateDesc(
    await getCollection("posts", ({ data }) => !data.draft),
  ).slice(0, 10);
  const recentPosts = posts.map(
    (post) => `- [${post.data.title}](${markdownPath(`/posts/${post.id}/`)})`,
  );

  return markdownResponse(
    [
      "# Jakob Friedrich",
      "",
      "I build practical software around developer tools, AI-assisted workflows, and reliable web systems.",
      "",
      "## Navigation",
      "",
      `- [About](${markdownPath("/about/")})`,
      `- [Posts](${markdownPath("/posts/")})`,
      `- [Projects](${markdownPath("/projects/")})`,
      "",
      "## Recent Posts",
      "",
      ...recentPosts,
      "",
      "## Links",
      "",
      "- [GitHub](https://github.com/jakobtfr)",
      "- [LinkedIn](https://www.linkedin.com/in/jakob-friedrich/)",
      "- [Email](mailto:jakob.friedrich05@gmail.com)",
      "",
      markdownFooter(),
    ].join("\n"),
    "index.md",
  );
}
