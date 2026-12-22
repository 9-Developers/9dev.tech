# [9dev.tech](https://9dev.tech)

[![Discord](https://img.shields.io/discord/452233740408717313?color=738ADB&label=discord&logo=discord)][1]
[![License](https://img.shields.io/badge/license-BSD%203--Clause-blue.svg)][2]
[![Build](https://git.9dev.tech/9-Developers/9dev.tech/badges/workflows/build.yml/badge.svg?branch=main&event=push&label=Build&labelColor=1e1e2e&style=flat&logo=forgejo&logoColor=white)][3]
[![Security](https://git.9dev.tech/9-Developers/9dev.tech/badges/workflows/security.yml/badge.svg?branch=main&event=push&label=Security&labelColor=1e1e2e&style=flat&logo=trivy&logoColor=white)][4]

The 9 Developers website: projects, blog posts, and author profiles. Built with
Rust, Axum, HTMX, and PostgreSQL.

## Prerequisites

- [Rust](https://rustup.rs); `rust-toolchain.toml` selects the version
- [Tailwind CSS standalone CLI](https://github.com/tailwindlabs/tailwindcss/releases/tag/v4.3.5)
  4.3.5, on `PATH` as `tailwindcss`
- Docker with Compose, or your own PostgreSQL 18 server

## Running locally

```sh
cp .env.example .env
docker compose up -d --wait postgres
cargo run -- migrate
docker compose run --rm seed   # optional sample content
cargo run
```

Open <http://localhost:8080>.

## Managing the site

Every admin is an author. Create an admin account from an interactive terminal:

```sh
cargo run -- admin create <username>
```

The author page address comes from the username. If that author already exists, the
new admin takes over the existing profile. Sign in at `/login` to write posts, manage
tags, and edit your profile.

Any admin can edit, unpublish, or delete any post, but posts keep their original
authors.

## Configuration

Set these in the environment or in `.env`. Exported variables take precedence.

| Variable                   | Default   | Purpose                              |
| -------------------------- | --------- | ------------------------------------ |
| `AUTH_CLIENT_IP_MODE`      | `direct`  | How login limits identify clients: `direct`, `railway`, or `trusted-proxy` |
| `AUTH_TRUSTED_PROXY_CIDRS` | None      | Comma-separated proxy networks for `trusted-proxy` |
| `CSRF_ALLOWED_ORIGINS`     | None      | Comma-separated origins that can submit admin forms, such as `https://9dev.tech`. Set this in production. |
| `DATABASE_URL`             | Required  | PostgreSQL connection URL            |
| `DATABASE_MAX_CONNECTIONS` | `5`       | Connection pool size                 |
| `HOST`                     | `0.0.0.0` | Listen address                       |
| `PORT`                     | `8080`    | Listen port                          |
| `RUST_LOG`                 | `info`    | Log filter                           |

Release builds require HTTPS for the login cookie. Set `AUTH_CLIENT_IP_MODE` to match
your proxy, or all visitors share one login limit.

Run `nine-dev-tech migrate` before starting a new version. The server refuses to
start when its migrations are missing or do not match the executable. `/health` reports
whether the database is reachable.

To export logs and metrics to Grafana Cloud, follow the
[shared setup guide](https://git.9dev.tech/9-Developers/9dev-site-lib/src/branch/main/observability/README.md).

[1]: https://discord.gg/KTgshSbEUU
[2]: https://opensource.org/license/bsd-3-clause
[3]: https://git.9dev.tech/9-Developers/9dev.tech/actions?workflow=build.yml
[4]: https://git.9dev.tech/9-Developers/9dev.tech/actions?workflow=security.yml
