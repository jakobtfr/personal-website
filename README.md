# Personal Website

Static personal site plus a minimal Rust API for contact form submission.

## Static Site Preview

Open `index.html` directly in a browser, or serve the folder with any static server:

```bash
python3 -m http.server 8080
```

## Rust API

Run the backend locally:

```bash
cargo run
```

By default it listens on `127.0.0.1:3001` and uses the stub email provider.
JSON request bodies are capped at 64 KiB.

### Environment

| Variable | Required | Default | Notes |
| --- | --- | --- | --- |
| `BIND_ADDR` | No | `127.0.0.1:3001` | Socket address for the API server. |
| `ALLOWED_ORIGIN` | Production only | unset | Enables CORS for exactly one origin, for example `http://localhost:4321`. Production is detected when `APP_ENV`, `RUST_ENV`, `ENVIRONMENT`, or `NODE_ENV` is `production`. |
| `EMAIL_PROVIDER` | No | `stub` | Supported values: `stub`, `resend`. |
| `CONTACT_TO_EMAIL` | With `EMAIL_PROVIDER=resend` | unset | Recipient address for contact messages. |
| `CONTACT_FROM_EMAIL` | With `EMAIL_PROVIDER=resend` | unset | Verified sender address for Resend. |
| `RESEND_API_KEY` | With `EMAIL_PROVIDER=resend` | unset | Resend API key. Never log this value. |
| `RUST_LOG` | No | `personal_website_api=info,tower_http=info` | Tracing filter. |

Stub mode logs sanitized metadata only: name length, email domain, and message length. It does not log the contact message body.

### API Examples

Health check:

```bash
curl -i http://127.0.0.1:3001/health
```

Expected response:

```json
{ "ok": true }
```

Submit a contact message:

```bash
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

### Expected Deploy Shape

Deploy the static site and API as separate services. The Astro/static site calls the API base URL from the browser, and the API is configured with `ALLOWED_ORIGIN` set to the exact site origin. For production email delivery, configure `EMAIL_PROVIDER=resend`, `CONTACT_TO_EMAIL`, `CONTACT_FROM_EMAIL`, and `RESEND_API_KEY` in the API runtime environment.

## Structure

- `index.html` - page content and semantic layout
- `styles.css` - responsive visual system
- `script.js` - small progressive enhancements
- `src/main.rs` - API entry point
- `src/config.rs` - environment config
- `src/routes.rs` - axum router and handlers
- `src/contact.rs` - contact payload validation
- `src/email.rs` - email provider abstraction, stub, and Resend implementation
- `src/error.rs` - JSON error responses

## Rust Quality Gates

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```
