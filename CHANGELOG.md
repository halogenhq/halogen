# Changelog

All notable changes to `halogen-media-library` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- `MediaLibraryText`, the plugin's catalog, is public, so an application rewords its messages or gives it another locale with the panel's `catalog_translations::<MediaLibraryText>(locale, json)`.
- In Go, `Catalog`, the plugin's catalog, is exported, for the panel's `CatalogTranslations(medialibrary.Catalog, locale, json)`.
- Vietnamese, beside English, in both editions: the plugin's catalog has `lang/vi.json`, key for key of `lang/en.json`.
- The `MediaUpload` field, of one collection of a record's media: it uploads files through the panel's upload route and hands each to Spatie's media library as a stream, and reorders, renames, crops and deletes the media. A crop is the media's manipulation, so the original stays whole. The field refuses another record's media as the user types, leaves no file behind when its save rolls back, copies its media to a replicated record, and keeps its signed links out of the edit page's version. Its words come from the plugin's catalog.
- The `MediaThumbnails` column, which reads a page's media with one query, and entry.
- The Media page, which lists every collection's media, filtered by owner type, collection and type, with a download of the original, a rename, the conversions generated again on the queue, three times an hour for a user, and a delete, to users that `MediaUser` lets in. A panel with tenants shows it only after `across_tenants()`.
- A private collection's files reach the browser by a link that lasts thirty minutes: the disk's own where it signs one, else a signed route of the plugin's.
- The same abilities under the same names in both editions, which a panel lists and its grant hooks answer: `MediaPolicy::view_any`, `create`, `view`, `update` and `delete`, `DownloadMedia::authorize`, `RenameMedia::authorize` and `RegenerateConversions::authorize`.

### Fixed

- The limit of a `MediaUpload` field names the field by its label in its message, as the panel's own rules do, not by its name.
