# Personal Website

Personal website repository. The intended app shape is a simple Astro frontend
with a minimal Rust backend.

## Deployment Plan

Use a free-first setup:

1. **Astro frontend on Cloudflare Pages**
   - Best fit for the public site shell, static pages, assets, and content.
   - Connect the GitHub repository to Cloudflare.
   - Set the build command to the Astro build command.
   - Set the output directory to Astro's build output.
   - Add a custom domain later when the content is ready.

2. **Rust backend on Cloudflare Workers when possible**
   - Best fit if the backend is small HTTP/API logic.
   - Write the backend with Cloudflare's Rust Worker support through
     `workers-rs`.
   - Keep API routes under a clear prefix such as `/api/*`.
   - Use Cloudflare routing so the site and API can share one domain later.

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

1. Deploy Astro as a static frontend on Cloudflare Pages or GitHub Pages.
2. Deploy the Rust backend as a Render free web service.
3. Configure the frontend with the backend URL as an environment variable.
4. Add CORS on the Rust backend for the frontend domain.

Render free services are useful for prototypes and hobby projects, but they can
sleep when idle. That is fine for a low-traffic personal site, but Cloudflare
Workers is a cleaner default if the backend fits its runtime.

Official reference:

- Render free services:
  https://render.com/docs/free

## Suggested Project Layout

```text
.
+-- apps/
|   +-- web/          # Astro frontend
+-- crates/
|   +-- api/          # Rust backend
+-- README.md
+-- .gitignore
```

If the backend is a Cloudflare Worker, the Rust crate should target Workers and
publish through Wrangler. If the backend is a normal server, keep it as an
Axum/Actix/Rocket binary and deploy it through Docker or the host's Rust build
support.

## Local Preview

Open `index.html` directly in a browser, or serve the folder with any static server:

```bash
python3 -m http.server 8080
```

## Structure

- `index.html` - page content and semantic layout
- `styles.css` - responsive visual system
- `script.js` - small progressive enhancements

## Next Setup Steps

When replacing the static scaffold with the real app:

1. Create the Astro app under `apps/web`.
2. Move the current HTML/CSS into Astro pages/components.
3. Create the Rust backend under `crates/api`.
4. Choose the backend runtime:
   - Cloudflare Workers for the preferred free setup.
   - Render/Fly-style server process if the backend needs native server
     features.
5. Add build and deploy docs once the actual package manager and Rust framework
   are chosen.
