# Jakob Friedrich Personal Website

Static personal website built with Astro, TypeScript, MDX, and Bun.

## Live Site

- Production: https://personal-website-git.pages.dev
- Hosting: Cloudflare Pages
- Source: `jakobtfr/personal-website`
- Production branch: `main`

Cloudflare builds and deploys the site automatically after changes are merged
to `main`. See [DEPLOYMENT.md](./DEPLOYMENT.md) for the deployment runbook,
custom-domain plan, and pending work.

## Requirements

- [Bun](https://bun.sh/) 1.3.14 or newer

## Local Development

```sh
bun install
bun run dev
```

Astro prints the local URL when the development server starts.

Useful commands:

| Command | Purpose |
| --- | --- |
| `bun run dev` | Start the Astro development server |
| `bun run build` | Build the static site into `dist/` |
| `bun run preview` | Preview the production build locally |
| `bun run check` | Run Astro and TypeScript diagnostics |
| `bun run test` | Run unit tests |
| `bun run format:check` | Check formatting and lint rules |
| `bun run format` | Apply Biome formatting fixes |
| `bun run audit` | Check dependencies for high-severity vulnerabilities |
| `bun run ci` | Run the complete local quality gate |

## Environment

The site builds without a local `.env` file. These variables customize
production output:

| Variable | Default | Purpose |
| --- | --- | --- |
| `SITE_URL` | `https://jakobfriedrich.com` | Canonical origin used by Astro and the sitemap |
| `BASE_PATH` | `/` | Deployment subpath; keep `/` for domain-root deployments |
| `PUBLIC_MARKDOWN_HOST` | `jakobfriedrich.md` | Hostname that redirects HTML routes to their Markdown equivalents |

Example production build:

```sh
SITE_URL=https://personal-website-git.pages.dev \
BASE_PATH=/ \
PUBLIC_MARKDOWN_HOST=jakobfriedrich.md \
bun run build
```

## Content

Posts and projects are MDX content collections:

- Add posts under `src/content/posts/`.
- Add projects under `src/content/projects/`.
- Follow the schemas in `src/content.config.ts`.
- Set `draft: true` on a post to keep it out of published indexes.

The site generates both HTML and Markdown routes. Examples:

| HTML | Markdown |
| --- | --- |
| `/` | `/index.md` |
| `/about/` | `/about.md` |
| `/posts/example/` | `/posts/example.md` |

Markdown responses use `text/markdown` and render inline. When the site is
visited through `PUBLIC_MARKDOWN_HOST` or its `www` subdomain, HTML routes
redirect in the browser to the corresponding `.md` route.

## Structure

- `src/content/posts`: MDX posts
- `src/content/projects`: MDX projects
- `src/pages`: HTML and Markdown routes
- `src/layouts`: shared page and article layouts
- `src/components`: reusable Astro components
- `src/lib`: shared helpers and unit tests
- `public`: static assets and Cloudflare `_headers`
- `.github/workflows`: CI, CodeQL, and dependency review

## Quality Gates

Run the same checks used by CI before merging:

```sh
bun run ci
```

GitHub Actions runs these checks on pull requests and pushes to `main`.
