# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- Forgejo icon
- Forgejo Actions build and security workflows

### Changed

- Point code, download, and organization links to Forgejo
- Link 9craft to Yggdrasil
- Upgrade Next.js to 16.5.1, Convex to 1.51.1, and Tailwind CSS to 4.3.5
- Require Node.js 26 and upgrade `@types/node` to 26.6.11
- Run the build workflow on a Linux runner, since Turbopack has no native
  FreeBSD bindings

### Deprecated

### Fixed

- Vulnerable dependencies reported by Trivy (Next.js, PostCSS, nanoid, sharp,
  source-map-js, ws)

### Removed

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
