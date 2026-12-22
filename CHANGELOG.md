# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- Admin for writing posts, managing tags, and editing author profiles
- `admin create` command for admin accounts
- Posts with several authors, shown in byline order
- Ordered author links
- Open-source licenses page
- Forgejo icon
- Forgejo Actions build and security workflows

### Changed

- Rewrite the site in Rust with Axum, Askama, HTMX, and PostgreSQL
- Rename 9craft to Yggdrasil and Ixibot to Hermod, including their page URLs
- Load more posts without JavaScript through page links
- Show dates in UTC
- Self-host the Mulish and Source Code Pro fonts
- Point code, download, and organization links to Forgejo

### Fixed

- Wrong alternative text on project logos and author pictures
- Header and project layout on small screens

### Removed

- Next.js, Convex, and Vercel analytics
- 9craft.tech link; the site was never published
- GitLab pipeline
- Ixibot code and download links; the Hermod repository is private
- Contributing guide and code of conduct

## [0.5.1] - 2026-03-12

### Added

- Facebook icon
- LinkedIn icon

### Changed

- Fixed link formatting (text color)
- Move author components into \[slug\] folder

## [0.5.0] - 2026-03-12

### Added

- Tags page

### Changed

- Moved src/components to src/app/\_components
- Refactored posts component for use in both Blogs page and Tag page

## [0.4.0] - 2026-02-26

### Added

- Social/link icons
- Authors page

### Changed

- Theme selector
- Blog pagination
- Database schema (links/icons)
- Link formatting

## [0.3.0] - 2026-02-25

### Added

- Valorant Randomizer project
- Projects page
- 9craft page
- Ixibot page
- Valorant Randomizer page

### Changed

- Changed /projects to /project

## [0.2.0] - 2026-02-24

### Added

- GitLab pipeline
- Blog page

## [0.1.0] - 2026-02-20

### Added

- Header
  - Title
  - Navigation
  - Settings
- Home page
