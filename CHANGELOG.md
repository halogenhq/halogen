# Changelog

All notable changes to `halogen-settings` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- Typed groups of settings in one table, which the application's code loads and saves, the application's or a tenant's.
- A store for a schema page, which reads the group's row and checks each save against its revision, so that a save that another overtook merges in the form.
- A cache of each group for the application's reads, which a save fills once it commits and a read never overwrites.
- A `Secret` stored encrypted with the application's key, in the table and in the cache, at any depth of the group: under an `Option`, in a list, in a map or in a nested struct.
