const WORDS_PER_MINUTE = 200;
const FULL_SITE_URL = "https://jakobtfr.github.io/personal-website/";

export function readingTime(markdown: string): number {
  const words = markdown
    .replace(/```[\s\S]*?```/g, " ")
    .replace(/`[^`]*`/g, " ")
    .replace(/<[^>]*>/g, " ")
    .replace(/[#>*_[\]()-]/g, " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean).length;

  return Math.max(1, Math.ceil(words / WORDS_PER_MINUTE));
}

export function markdownResponse(markdown: string, filename: string): Response {
  return new Response(`${markdown.trim()}\n`, {
    headers: {
      "Content-Disposition": `inline; filename="${filename}"`,
      "Content-Type": "text/markdown; charset=utf-8",
    },
  });
}

export function markdownFooter(): string {
  return [
    "---",
    "",
    `*This is the markdown-only version. Visit the [full website](${FULL_SITE_URL}) for the complete experience.*`,
  ].join("\n");
}
