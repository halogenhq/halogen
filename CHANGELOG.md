# Changelog

All notable changes to `halogen-backup` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- `BackupText`, the plugin's catalog, is public, so an application rewords its messages or gives it another locale with the panel's `catalog_translations::<BackupText>(locale, json)`.
- Vietnamese, beside English, in both editions: the plugin's catalog has `lang/vi.json`, key for key of `lang/en.json`.
- A Backups page with a card for each monitored destination, which says what is wrong with it, how old its newest archive is and how much room its archives take, and the archives of all of them in one list.
- **Back up now**, which makes a whole backup on the `backups` queue, one at a time and five an hour for each user, which the panel follows and whose database notification says how it went. A run that fails as a whole, scheduled or not, shows on a card until a run succeeds.
- Downloads streamed from the disk, behind an ability of their own and the user's password.
- Deleting an archive, but for the newest of its destination.
- The number of unhealthy destinations in the sidebar.
- Every word from one catalog, `lang/en.json`, the same in both editions, which a Go application translates with `CatalogTranslations`.
- The same abilities under the same names in both editions, which a panel lists and its grant hooks answer: `BackupPolicy::view_any`, `create`, `view`, `update` and `delete`, `DownloadArchive::authorize` and `BackUpNow::authorize`.

### Fixed

- The cards and **Back up now**'s notification say what went wrong in the plugin's words, in the reader's locale, and leave laravel-backup's English to the log: the run's error, the disk's and the messages of the application's own checks. A run of **Back up now** that fails is reported.
