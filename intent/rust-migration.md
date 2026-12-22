# Intent: Run 9dev.tech on the same stack as the other sites

Status: draft
Linear: 9DEV-151, 9DEV-152, 9DEV-153
Repos: 9dev.tech

## Problem

9dev.tech is built with Next.js and Convex and hosted on Vercel. The other sites use Rust, Axum,
HTMX, and Railway, so this one needs separate tooling, hosting, and upkeep. The live site has no
published posts.

## Outcome

Visitors see the same pages and design, served by the shared stack. Posts can have several authors.
Admins write and publish posts from the site. Projects appear under their current names, Yggdrasil
and Hermod.

## Success criteria

- `9dev.tech` is served from Railway, and the Vercel and Convex projects are gone.
- Every page of the old site has an equivalent.
- An admin can publish a post with more than one author.

## Scope

In:

- Public pages, an admin for posts, tags, and authors, and staging and production environments.

Out:

- Redirects from the old project URLs.
- An RSS feed and tag search.
- Moving shared admin code into `9dev-site-lib`.

## Constraints

- PostgreSQL, with the same conventions as `ixirsii.tech`.
- Staging deploys from `main` and production from a `production` branch.

## Open questions

- Is the problem statement above the full reason for the move? It was inferred from the request to
  match the other sites.
