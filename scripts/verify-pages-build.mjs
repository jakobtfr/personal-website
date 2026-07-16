import { existsSync, readFileSync } from "node:fs";

const productionRoot = "https://jakobtfr.github.io/personal-website/";

function read(path) {
  return readFileSync(path, "utf8");
}

function requireMatch(content, expected, file) {
  if (!content.includes(expected)) {
    throw new Error(`${file} does not contain ${JSON.stringify(expected)}`);
  }
}

if (!existsSync("dist/.nojekyll")) {
  throw new Error("dist/.nojekyll is missing");
}

const indexHtml = read("dist/index.html");
requireMatch(indexHtml, 'href="/personal-website/"', "dist/index.html");
requireMatch(
  indexHtml,
  'data-markdown-path="/personal-website/index.md"',
  "dist/index.html",
);
requireMatch(indexHtml, 'href="/personal-website/_astro/', "dist/index.html");
requireMatch(
  indexHtml,
  'src="/personal-website/avatar.png"',
  "dist/index.html",
);

const indexMarkdown = read("dist/index.md");
requireMatch(
  indexMarkdown,
  "[About](/personal-website/about.md)",
  "dist/index.md",
);
requireMatch(
  indexMarkdown,
  `[full website](${productionRoot})`,
  "dist/index.md",
);

const sitemap = read("dist/sitemap-0.xml");
requireMatch(sitemap, `<loc>${productionRoot}</loc>`, "dist/sitemap-0.xml");

console.log("GitHub Pages artifact verified.");
