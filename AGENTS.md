# 9dev.tech

Rust 2024 site for [9 Developers](https://9dev.tech): Axum, Askama, HTMX, SQLx, and
PostgreSQL. `../ixirsii.tech` is the reference for shared conventions.

## Commands

| Command | Purpose |
| --- | --- |
| `docker compose up -d --wait postgres` | Start local PostgreSQL 18 on `127.0.0.1:55433` |
| `cargo run -- migrate` | Apply embedded migrations |
| `docker compose run --rm seed` | Add development fixtures (rerunnable) |
| `cargo run -- admin create <username>` | Create an admin and their author profile; needs a terminal |
| `cargo run` | Run the site |
| `cargo fmt --all -- --check` | Check formatting |
| `cargo clippy --locked --all-targets -- -D warnings` | Lint |
| `cargo test --locked --all-targets` | Test; needs `DATABASE_URL` and permission to create databases |
| `cargo sqlx prepare -- --all-targets` | Refresh `.sqlx/` after changing SQL or migrations |

Install Tailwind CSS CLI 4.3.5 as `tailwindcss` and `sqlx-cli` 0.9.0. Commit `Cargo.lock`,
`.sqlx/`, and the generated `public/main.css`; CI rejects stale CSS.

`.env.example` sets `SQLX_OFFLINE=true` because `migrate` must compile before it can create the tables
that live query checks need. New or changed queries fail to compile until `.sqlx/` is refreshed.

## Architecture

- `src/main.rs`: startup, configuration, routes, `/health`, and the `migrate` command.
- `src/page/`: route handlers. Pages extend `templates/base.html`; `section` selects the active
  navigation link.
- `src/page/project.rs`: project data. A project's image is `public/images/project/<slug>.webp`.
- `src/page/admin/`: admin pages, in templates under `templates/admin/`. `admin_routes` in `src/main.rs`
  applies login, session, and origin checks; put new admin routes before its `require_admin` layer.
- `src/auth.rs`, `src/session.rs`, `src/csrf.rs`, `src/login_csrf.rs`: login limits, sessions, and form
  tokens, ported from `ixirsii.tech`. Port security fixes between the two.
- `src/database/`: SQLx checked queries. `schema.rs` verifies at startup that this release's migrations
  are applied and unchanged, and accepts newer ones.
- `src/icon.rs`: icon keys that `author_links.icon` accepts. Unknown keys show the website icon.
- `build.rs`: generates fonts and Catppuccin aliases, compiles CSS, and registers public files.
  Register new files there; a test fails for unregistered ones.
- `nine_dev_site_lib`: palette, theme switcher, icons, HTMX, security headers, and telemetry. It is
  pinned to a Git commit until a release includes the Forgejo icon.

## Content rules

- Only posts with `published_at` in the past are public. Every public query must apply this.
- `post_authors.position` is byline order and `author_links.position` is display order. Authors with
  posts cannot be deleted.
- Each admin has exactly one author. The server sets a new post's author to the signed-in admin; never
  take an author from a form. Editing never changes `post_authors`.
- Any admin can change any post, but only their own profile.
- Every change to a post sets `updated_at` and `updated_by`. Renaming or deleting a tag does not count,
  or every tagged post would show a new update date. `updated_at` is also the version that
  detects conflicting edits. Show `updated_by` only in the admin.
- Unpublishing moves `published_at` to `previously_published_at` so that it can be restored.
- Log unpublishing, republishing, and deletion to `AUDIT_TARGET` with the admin and post title,
  including when saving the editor hides or restores a post.
- Every admin form that changes data must check its CSRF token in the handler.
- `authors.picture` is a file name under `public/images/profile/`.
- Render Markdown through `render_markdown`, which sanitizes it. Never mark other database text
  `|safe`.
- "Load more" is a normal link to the next page. HTMX replaces it with that page's `#posts` children.
- The CSP allows same-origin resources only, with no inline scripts or styles.

## Migrations

Never edit an applied migration. The previous release keeps serving while the pre-deploy migration
runs, and can restart or be redeployed afterwards. Nothing checks that it is compatible with a newer
schema, so add new structures first and remove old ones only after the releases that use them can no
longer be rolled back to.

## CI and deployment

Forgejo runs `build.yml` on `rust/freebsd/amd64` with PostgreSQL, and `security.yml`. These checks do
not gate Railway deployments.

Railway builds the GitHub mirror with Railpack; `railpack.json` installs the Tailwind CLI. The build
also downloads `nine_dev_site_lib` from `git.9dev.tech`, so it fails while Forgejo is not publicly
reachable.

| Environment | Branch | Domain |
| --- | --- | --- |
| `staging` | `main` | `beta.9dev.tech` |
| `production` | `production` | `9devtech-production.up.railway.app` until the cutover, then `9dev.tech` |

The cutover is tracked in 9DEV-153. Until then, `9dev.tech` serves the last Next.js deployment on
Vercel; its builds are turned off.

Railway deploys even when Forgejo's checks fail, so move `production` only to a commit on `main` that
passed them.

`.railway/railway.go` defines the app and Postgres in both environments. Nothing applies it
automatically. After changing it, test it, read the plan, then apply it:

```sh
(cd .railway && go test ./...)
railway link --project ba548c83-4c96-49c4-8c84-2df538de8982 --environment staging
railway config plan --environment staging
railway config apply --environment staging
```

- The file owns every variable on the app. An apply deletes variables that it does not declare. The
  `OTEL_*` values are set in the dashboard and preserved.
- Domains are not in the file, because Railway cannot register them from it. Add them with
  `railway domain <domain> --port 8080`, then create the DNS records it prints. Expect some 526 errors
  for a few minutes while the certificate is issued.
- Never give the app a TCP proxy. Login limits trust the client address set by Railway's HTTP edge.
- After a failed build, use `railway redeploy --from-source`; a plain redeploy needs an existing image.
