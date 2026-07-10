# Jakob Friedrich Personal Website

Static personal website built with Astro, TypeScript, MDX, and Bun.

## Commands

```sh
bun install
bun run dev
bun run ci
```

## Environment

- `SITE_URL`: canonical origin used for sitemap. The current default is
  `https://jakobfriedrich.com`; override it for the production domain.
- `BASE_PATH`: optional deploy subpath. The current default is
  `/`; set it only if the site is deployed under a subpath.
- `PUBLIC_MARKDOWN_HOST`: hostname that should redirect each HTML route to its
  markdown equivalent. The default is `jakobfriedrich.md`.

## Markdown Domain

Point `jakobfriedrich.md` and `www.jakobfriedrich.md` at the same deployment as
the main site. Requests on that hostname redirect in the browser:

- `/` to `/index.md`
- `/about/` to `/about.md`
- `/posts/example/` to `/posts/example.md`

The generated `.md` routes respond with `text/markdown` and render inline.

## Deployment Plan

Use a free-first setup:

1. **Astro frontend on Cloudflare Pages**
   - Best fit for the public site shell, static pages, assets, and content.
   - Connect the GitHub repository to Cloudflare.
   - Set the build command to `bun run build`.
   - Set the output directory to `dist`.
   - Set `SITE_URL` and `BASE_PATH` for the production domain.
   - Add a custom domain later when the content is ready.

Official references:

- Astro on Cloudflare:
  https://docs.astro.build/en/guides/deploy/cloudflare/
- Cloudflare Pages for Astro:
  https://developers.cloudflare.com/pages/framework-guides/deploy-an-astro-site/

## Structure

- `src/content/posts`: MDX posts
- `src/content/projects`: MDX projects
- `src/pages`: static routes
- `src/components`: small Astro components
- `src/lib`: shared frontend helpers and unit tests
- `.github/workflows`: frontend CI, CodeQL, and dependency review

## Quality Gates

```sh
bun run ci
```
