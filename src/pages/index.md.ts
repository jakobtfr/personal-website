import { markdownFooter, markdownResponse } from "@/lib/markdown";
import { markdownPath } from "@/lib/paths";

export function GET() {
  return markdownResponse(
    [
      "# Jakob Friedrich (@jakobtfr)",
      "",
      "I build practical software around developer tools, AI-assisted workflows, and reliable web systems.",
      "",
      "## Navigation",
      "",
      `- [About](${markdownPath("/about/")})`,
      `- [Recent Posts](${markdownPath("/posts/")})`,
      `- [Projects](${markdownPath("/projects/")})`,
      `- [CV](${markdownPath("/cv/")})`,
      "",
      "## Links",
      "",
      "- GitHub: [@jakobtfr](https://github.com/jakobtfr)",
      "- LinkedIn: [Jakob Friedrich](https://www.linkedin.com/in/jakob-friedrich/)",
      "- Email: jakob.friedrich05@gmail.com",
      "",
      markdownFooter(),
    ].join("\n"),
    "index.md",
  );
}
