# Jakob Friedrich Personal Website

Static personal website built with Astro, TypeScript, MDX, Pagefind, and Bun.
The intended long-term app shape is an Astro frontend with a minimal Rust
backend for contact/API routes.

## Commands

```sh
bun install
bun run dev
bun run ci
```

## Environment

- `SITE_URL`: canonical origin used for sitemap and RSS. The current default is
  `https://jakobfriedrich.com`; override it for the production domain.
- `BASE_PATH`: optional deploy subpath. The current default is
  `/`; set it only if the site is deployed under a subpath.
- `PUBLIC_CONTACT_API_URL`: optional contact API endpoint. If omitted, the
  contact form falls back to `mailto:`.

## Deployment Plan

Use a free-first setup:

1. **Astro frontend on Cloudflare Pages**
   - Best fit for the public site shell, static pages, assets, and content.
   - Connect the GitHub repository to Cloudflare.
   - Set the build command to `bun run build`.
   - Set the output directory to `dist`.
   - Set `SITE_URL` and `BASE_PATH` for the production domain.
   - Add a custom domain later when the content is ready.

2. **Rust backend on Cloudflare Workers when possible**
   - Best fit if the backend is small HTTP/API logic.
   - Write the backend with Cloudflare's Rust Worker support through
     `workers-rs`.
   - Keep API routes under a clear prefix such as `/api/*`.
   - Use Cloudflare routing so the site and API can share one domain later.
   - Point `PUBLIC_CONTACT_API_URL` at the contact endpoint.

This keeps hosting free for a small personal site, avoids a sleeping backend,
and keeps the production surface small.

Official references:

- Astro on Cloudflare:
  https://docs.astro.build/en/guides/deploy/cloudflare/
- Cloudflare Pages for Astro:
  https://developers.cloudflare.com/pages/framework-guides/deploy-an-astro-site/
- Rust on Cloudflare Workers:
  https://developers.cloudflare.com/workers/languages/rust/

## Fallback Deployment

If the Rust backend needs a normal long-running server process, use a free web
service host for the backend and keep Astro static:

1. Deploy Astro as a static frontend on Cloudflare Pages.
2. Deploy the Rust backend as a Render free web service.
3. Configure `PUBLIC_CONTACT_API_URL` with the backend URL.
4. Add CORS on the Rust backend for the frontend domain.

Render free services are useful for prototypes and hobby projects, but they can
sleep when idle. That is fine for a low-traffic personal site, but Cloudflare
Workers is a cleaner default if the backend fits its runtime.

Official reference:

- Render free services:
  https://render.com/docs/free

## Structure

- `src/content/posts`: MDX posts
- `src/content/projects`: MDX projects
- `src/pages`: static routes, RSS, and search page
- `src/components`: small Astro components
- `src/lib`: shared helpers and unit tests
- `.github/workflows`: CI, CodeQL, and dependency review

## Next Setup Steps

When adding the Rust backend:

1. Create the Rust backend under `crates/api` or a separate `api/` directory.
2. Choose the backend runtime:
   - Cloudflare Workers for the preferred free setup.
   - Render/Fly-style server process if the backend needs native server
     features.
3. Wire the deployed contact endpoint through `PUBLIC_CONTACT_API_URL`.
4. Add backend build and deploy docs once the Rust framework/runtime is final.
