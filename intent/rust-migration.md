# Intent: Run 9dev.tech on the same stack as the other sites

Status: accepted
Linear: 9DEV-151, 9DEV-152, 9DEV-153
Repos: 9dev.tech

## Problem

9dev.tech is built with Next.js and Convex and hosted on Vercel. The other sites use Rust, Axum,
HTMX, and Railway, so this one needs separate tooling, hosting, and upkeep. The live site has no
published posts.

## Outcome

Visitors see the same pages and design, served by the shared stack. Every admin is an author with a
public profile, and writes and publishes posts under their own name. Projects appear under their
current names, Yggdrasil and Hermod.

## Success criteria

- `9dev.tech` is served from Railway, and the Vercel and Convex projects are gone.
- Every page of the old site has an equivalent.
- Several admins can each publish posts as themselves.
- An admin cannot publish a post as another author.
- Any admin can edit, unpublish, or delete any post, and the byline stays the same.
- Admins can see who last edited a post and when. Deletions are logged.

## Scope

In:

- Public pages, an admin for posts, tags, and authors, and staging and production environments.

Out:

- Separate site admin and author roles, each with its own dashboard. These come later.
- Redirects from the old project URLs.
- An RSS feed and tag search.
- Full revision history for posts.
- Moving shared admin code into `9dev-site-lib`.

## Constraints

- PostgreSQL, with the same conventions as `ixirsii.tech`.
- Staging deploys from `main` and production from a `production` branch.
- Site admin is a trusted role. Misuse is handled as a personnel matter, so posts have no per-owner
  restrictions.
- Admins edit only their own author profile.
