# Jakob Friedrich Personal Website

Static personal website built with Astro, TypeScript, MDX, Pagefind, and Bun,
plus a minimal Rust API for contact form submission.

## Commands

```sh
bun install
bun run dev
bun run ci
```

Run the backend locally:

```sh
cargo run -p personal-website-api
```

By default it listens on `127.0.0.1:3001` and uses the stub email provider.
JSON request bodies are capped at 64 KiB.

## Environment

Frontend:

- `SITE_URL`: canonical origin used for sitemap and RSS. The current default is
  `https://jakobfriedrich.com`; override it for the production domain.
- `BASE_PATH`: optional deploy subpath. The current default is
  `/`; set it only if the site is deployed under a subpath.
- `PUBLIC_CONTACT_API_URL`: optional contact API endpoint. If omitted, the
  contact form falls back to `mailto:`.

Backend:

| Variable | Required | Default | Notes |
| --- | --- | --- | --- |
| `BIND_ADDR` | No | `127.0.0.1:3001` | Socket address for the API server. |
| `ALLOWED_ORIGIN` | Production only | unset | Enables CORS for exactly one origin, for example `http://localhost:4321`. Production is detected when `APP_ENV`, `RUST_ENV`, `ENVIRONMENT`, or `NODE_ENV` is `production`. |
| `EMAIL_PROVIDER` | No | `stub` | Supported values: `stub`, `resend`. |
| `CONTACT_TO_EMAIL` | With `EMAIL_PROVIDER=resend` | unset | Recipient address for contact messages. |
| `CONTACT_FROM_EMAIL` | With `EMAIL_PROVIDER=resend` | unset | Verified sender address for Resend. |
| `RESEND_API_KEY` | With `EMAIL_PROVIDER=resend` | unset | Resend API key. Never log this value. |
| `RUST_LOG` | No | `personal_website_api=info,tower_http=info` | Tracing filter. |

Stub mode logs sanitized metadata only: name length, email domain, and message
length. It does not log the contact message body.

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
   - Keep API routes under a clear prefix such as `/api/*`.
   - Use Cloudflare routing so the site and API can share one domain later.
   - Point `PUBLIC_CONTACT_API_URL` at the contact endpoint.

The current backend is a conventional Axum server. If it should run on
Cloudflare Workers, port `crates/api` to `workers-rs`. Until then, deploy it as
a normal Rust web service.

Official references:

- Astro on Cloudflare:
  https://docs.astro.build/en/guides/deploy/cloudflare/
- Cloudflare Pages for Astro:
  https://developers.cloudflare.com/pages/framework-guides/deploy-an-astro-site/
- Rust on Cloudflare Workers:
  https://developers.cloudflare.com/workers/languages/rust/

## Fallback Deployment

If the Rust backend stays as a normal long-running server process, use a free
web service host for the backend and keep Astro static:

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

## API Examples

Health check:

```sh
curl -i http://127.0.0.1:3001/health
```

Expected response:

```json
{ "ok": true }
```

Submit a contact message:

```sh
curl -i \
  -X POST http://127.0.0.1:3001/contact \
  -H 'Content-Type: application/json' \
  -d '{"name":"Ada Lovelace","email":"ada@example.com","message":"Hello from the website."}'
```

Accepted response:

```json
{ "ok": true }
```

Invalid contact response shape:

```json
{
  "ok": false,
  "errors": {
    "email": ["must be a valid email address"]
  }
}
```

## Structure

- `src/content/posts`: MDX posts
- `src/content/projects`: MDX projects
- `src/pages`: static routes, RSS, and search page
- `src/components`: small Astro components
- `src/lib`: shared frontend helpers and unit tests
- `crates/api/src/main.rs`: API entry point
- `crates/api/src/config.rs`: environment config
- `crates/api/src/routes.rs`: Axum router and handlers
- `crates/api/src/contact.rs`: contact payload validation
- `crates/api/src/email.rs`: email provider abstraction, stub, and Resend
  implementation
- `crates/api/src/error.rs`: JSON error responses
- `.github/workflows`: frontend CI, Rust CI, CodeQL, and dependency review

## Quality Gates

```sh
bun run ci
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```
