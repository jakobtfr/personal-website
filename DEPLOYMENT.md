# Deployment

This site is hosted on Cloudflare Pages using its GitHub integration.

## Current Production Setup

| Setting | Value |
| --- | --- |
| Cloudflare Pages project | `personal-website-git` |
| Production URL | https://personal-website-git.pages.dev |
| Git repository | `jakobtfr/personal-website` |
| Production branch | `main` |
| Build command | `bun run build` |
| Build output directory | `dist` |
| Root directory | Repository root |
| GitHub App access | Only `jakobtfr/personal-website` |

Cloudflare production variables:

| Variable | Current value |
| --- | --- |
| `SITE_URL` | `https://personal-website-git.pages.dev` |
| `BASE_PATH` | `/` |
| `PUBLIC_MARKDOWN_HOST` | `jakobfriedrich.md` |

The first Git-integrated production deployment was built from `main` commit
`7c64f76` on July 10, 2026.

## Normal Deployment

1. Open a pull request.
2. Wait for the GitHub quality gates to pass.
3. Merge the pull request into `main`.
4. Cloudflare Pages builds and deploys the new commit automatically.
5. Verify the production URL and relevant HTML and Markdown routes.

GitHub CI and Cloudflare Pages are separate checks. A successful GitHub build
does not by itself prove that the Cloudflare deployment succeeded.

## Verify a Deployment

Check the project and recent deployments:

```sh
bunx wrangler pages project list
bunx wrangler pages deployment list --project-name personal-website-git
```

Check representative production routes:

```sh
curl -I https://personal-website-git.pages.dev/
curl -I https://personal-website-git.pages.dev/about/
curl -I https://personal-website-git.pages.dev/about.md
curl -I https://personal-website-git.pages.dev/sitemap-index.xml
```

Expected results:

- HTML routes return `200` and `text/html`.
- `.md` routes return `200` and `text/markdown`.
- The sitemap contains the current `SITE_URL` origin.
- The Cloudflare deployment source matches the expected `main` commit.

## Rollback

Use the Cloudflare dashboard:

1. Open **Workers & Pages**.
2. Select `personal-website-git`.
3. Open **Deployments**.
4. Select the last known-good production deployment.
5. Choose **Rollback to this deployment**.

Do not replace the Git integration with a Direct Upload workflow. Normal
releases should continue to come from `main`.

## Custom Domains

The intended domain layout is:

| Purpose | Domains |
| --- | --- |
| Main website | `jakobfriedrich.com`, `www.jakobfriedrich.com` |
| Markdown-only website | `jakobfriedrich.md`, `www.jakobfriedrich.md` |

All four names can point to the same `personal-website-git` Pages project. The
site detects the Markdown hostname and redirects HTML paths to matching `.md`
paths.

### Domain Setup

1. Register the desired domains with Cloudflare Registrar or another registrar.
2. Add each registered domain to the Cloudflare account if its DNS is managed
   elsewhere.
3. Complete the nameserver change requested by Cloudflare, or add the DNS
   records required by the Pages custom-domain flow.
4. In **Workers & Pages > personal-website-git > Custom domains**, add each
   hostname.
5. Make `jakobfriedrich.com` the canonical website hostname and redirect
   `www.jakobfriedrich.com` to it.
6. Attach both Markdown hostnames to the same project. The application already
   recognizes the apex and `www` Markdown hosts.
7. Wait for DNS and Cloudflare-managed TLS certificates to become active.
8. Change the production `SITE_URL` variable to
   `https://jakobfriedrich.com`.
9. Trigger a new production deployment from `main`.
10. Verify HTML, Markdown redirects, response content types, canonical URLs,
    and sitemap origins on the custom domains.

Do not create a standalone CNAME without first adding the hostname through the
Pages custom-domain flow. Cloudflare uses that association to validate the
domain and provision TLS.

## Pending Work

As of July 10, 2026:

- [ ] Register `jakobfriedrich.com`.
- [ ] Register `jakobfriedrich.md`.
- [ ] Add the main and Markdown hostnames to `personal-website-git`.
- [ ] Configure canonical `www` redirects.
- [ ] Change `SITE_URL` to `https://jakobfriedrich.com` after DNS is active.
- [ ] Redeploy and verify the custom-domain and Markdown-host behavior.
- [ ] Decide whether to delete the legacy Direct Upload project
      `personal-website` at `personal-website-edq.pages.dev`.

The legacy project is intentionally retained until the Git-integrated project
and any custom domains are fully verified. It does not deploy automatically.

## References

- [Astro deployment on Cloudflare](https://docs.astro.build/en/guides/deploy/cloudflare/)
- [Cloudflare Pages for Astro](https://developers.cloudflare.com/pages/framework-guides/deploy-an-astro-site/)
- [Cloudflare Pages Git integration](https://developers.cloudflare.com/pages/configuration/git-integration/)
- [Cloudflare Pages custom domains](https://developers.cloudflare.com/pages/configuration/custom-domains/)
