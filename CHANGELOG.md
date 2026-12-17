# Changelog

All notable changes to `halogen-backup` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- A Backups page with a card for each monitored destination, which says what is wrong with it, and the archives of all of them in one list.
- **Back up now**, which makes a whole backup on the queue, one at a time and five an hour for each user, and shows how it ended. A scheduled run that fails shows too.
- Downloads streamed from the disk, behind an ability of their own and the user's password.
- Deleting a backup, but for the last one of its destination.
- The number of unhealthy destinations in the sidebar.

### Fixed

- In Rust, laravel-backup's service provider registers beside another Spatie package, whether the application or another plugin brings it.
