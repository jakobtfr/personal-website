const WORDS_PER_MINUTE = 200;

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
    "*This is the markdown-only version of jakobfriedrich.com. Visit [jakobfriedrich.com](https://jakobfriedrich.com) for the full experience.*",
  ].join("\n");
}
