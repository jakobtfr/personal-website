# Jakob Friedrich Personal Website

Static personal website built with Astro, TypeScript, MDX, and Bun.

## Commands

```sh
bun install
bun run dev
bun run ci
```

## Environment

- `SITE_URL`: canonical origin used for sitemap and RSS. Defaults to `https://jakobtfr.github.io`.
- `BASE_PATH`: optional deploy subpath. Defaults to `/personal-website` for GitHub Pages project hosting.
- `PUBLIC_CONTACT_API_URL`: optional contact API endpoint. If omitted, the contact form falls back to `mailto:`.

## Structure

- `src/content/posts`: MDX posts
- `src/content/projects`: MDX projects
- `src/pages`: static routes
- `src/components`: small Astro components
- `.github/workflows`: CI, CodeQL, and dependency review
