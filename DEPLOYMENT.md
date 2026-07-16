# Deployment

This site is deployed to GitHub Pages from the public
`jakobtfr/personal-website` repository.

## Current Production Setup

| Setting | Value |
| --- | --- |
| Production URL | https://jakobtfr.github.io/personal-website/ |
| Git repository | `jakobtfr/personal-website` |
| Production branch | `main` |
| Deployment workflow | `.github/workflows/deploy-pages.yml` |
| Deploy action | `actions/deploy-pages@v5` |
| Package manager | Bun 1.3.14 |
| Build output directory | `dist` |

GitHub Pages is free for this public repository.

The production build uses:

| Variable | Value |
| --- | --- |
| `SITE_URL` | `https://jakobtfr.github.io` |
| `BASE_PATH` | `/personal-website` |
| `PUBLIC_MARKDOWN_HOST` | `jakobfriedrich.md` |

`BASE_PATH` is required because this is a project site. A repository named
`jakobtfr.github.io` would deploy at the domain root, but no such repository is
currently used.

## Normal Deployment

1. Open a pull request.
2. Wait for the GitHub quality gates to pass.
3. Merge the pull request into `main`.
4. The **Deploy to GitHub Pages** workflow repeats the full quality gate with
   the production environment, verifies the generated artifact, and deploys it.
5. The workflow smoke-tests HTML, Markdown, and sitemap routes after deployment.

The deployment can also be started manually from the workflow's
`workflow_dispatch` trigger.

## Verify a Deployment

Check recent workflow runs:

```sh
gh run list --workflow deploy-pages.yml --branch main --limit 5
```

Inspect a failed run:

```sh
gh run view <run-id> --log-failed
```

Check representative production routes:

```sh
curl -I https://jakobtfr.github.io/personal-website/
curl -I https://jakobtfr.github.io/personal-website/about/
curl -I https://jakobtfr.github.io/personal-website/about.md
curl -I https://jakobtfr.github.io/personal-website/sitemap-index.xml
```

Expected results:

- HTML routes return `200`.
- Markdown routes return `200`.
- The sitemap uses the
  `https://jakobtfr.github.io/personal-website/` origin.
- The Pages deployment references the expected `main` commit.

GitHub Pages owns response headers and does not support Cloudflare-style
`_headers` configuration. The deployment workflow therefore verifies the live
Markdown content type after every release.

## Rollback

GitHub Pages deploys the current `main` build. To roll back:

1. Revert the problematic commit on `main`.
2. Push the revert.
3. Wait for the Pages workflow to deploy the reverted tree.
4. Verify the production routes.

Avoid rewriting published `main` history for a rollback.

## Custom Domains

GitHub Pages supports one custom domain per Pages site, plus the associated
`www` form. This means one Pages site cannot directly serve both of these
independent domains:

- `jakobfriedrich.com`
- `jakobfriedrich.md`

To preserve the two-domain design, use two Pages sites:

1. Keep this repository as the main HTML website.
2. Create a second repository and Pages site for the Markdown-only domain.
3. Give each Pages site its own custom domain and DNS records.

Alternatively, use only one custom domain and keep the Markdown routes under
that same domain.

Both proposed domains were still unregistered when checked on July 16, 2026.
Purchasing and configuring them is not part of the free GitHub Pages hosting.

## Cloudflare Migration

The previous Cloudflare deployments remain available as temporary rollback
targets:

| Project | URL | Deployment type |
| --- | --- | --- |
| `personal-website-git` | https://personal-website-git.pages.dev | Git-integrated |
| `personal-website` | https://personal-website-edq.pages.dev | Direct Upload |

Cloudflare may continue building `main` until its Git integration is disabled.
Do not delete either project until the GitHub Pages deployment and Markdown
routes have been verified.

## Pending Work

- [ ] Verify the first GitHub Pages deployment visually on desktop and mobile.
- [ ] Disable the Cloudflare Git integration after GitHub Pages is stable.
- [ ] Decide whether to delete the two Cloudflare Pages projects.
- [ ] Decide whether to register a custom domain.
- [ ] If using both `.com` and `.md`, create a separate Markdown Pages site.

## References

- [Astro deployment on GitHub Pages](https://docs.astro.build/en/guides/deploy/github/)
- [GitHub Pages custom workflows](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)
- [GitHub Pages custom domains](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages)
