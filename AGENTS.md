# 9dev.tech

Next.js 16.5 App Router site for [9 Developers](https://www.9dev.tech). Hosted on Vercel.

## Quick start

```bash
pnpm install
pnpm dev          # next dev (Turbopack)
pnpm check        # lint + format:check + typecheck (CI gate)
pnpm lint         # eslint
pnpm format:write # prettier --write
pnpm typecheck    # tsc --noEmit
```

Env validation (`src/env.js`) uses `@t3-oss/env-nextjs` with Zod. Requires `NEXT_PUBLIC_CONVEX_URL` and `NEXT_PUBLIC_CONVEX_SITE_URL`. Pass `SKIP_ENV_VALIDATION` to bypass.

## Architecture

| Area | Path | Role |
|------|------|------|
| Pages | `src/app/` | App Router, RSC-first |
| Backend | `src/convex/` | Convex query functions (posts, authors, tags) |
| Providers | `src/providers/` | `ConvexClientProvider`, `ThemeProvider` |
| Styling | `src/styles/globals.css` | Tailwind 4 + Catppuccin theme |
| Utilities | `src/functions/` | Icon lookup |

Path alias `~/*` → `./src/*`.

## Convex schema (src/convex/schema.ts)

Tables: `dev_authors`, `dev_author_links`, `dev_icons`, `dev_posts`, `dev_post_tags`, `dev_tags`.
Generated types live in `src/convex/_generated/` (do not edit manually).
Test data in `src/convex/test-data/` (JSONL files).

## Code style

- **Imports**: grouped `builtin → external → internal → [sibling,parent] → index → object`. Alphabetical within groups. Use inline type imports (`import { type Foo }`). Enforced by `eslint-plugin-import`.
- **Unused vars**: warn, ignore `_`-prefixed.
- **Formatting**: Prettier + `prettier-plugin-tailwindcss`.
- **Commits**: [Semantic commit messages](https://gist.github.com/joshbuchea/6f47e86d2510bce28f8e7f42ae84c716).

## Conventions

- Use `"use client"` only where interactivity is needed (Convex hooks, theme toggle, settings).
- Components in `src/app/_components/` with barrel `index.ts`.
- Route groups, page/layout co-location patterns, and `_components/` mirror standard Next.js conventions.
