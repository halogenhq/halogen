# Changelog

All notable changes to `halogen-operations` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- `OperationsText`, the plugin's catalog, is public, so an application rewords its messages or gives it another locale with the panel's `catalog_translations::<OperationsText>(locale, json)`.
- Vietnamese, beside English, in both editions: the plugin's catalog has `lang/vi.json`, key for key of `lang/en.json`.
- A Queues page with a card for the default connection's queue and each queue that the plugin names, which says how long its oldest job has waited, and the lists of the failed jobs, the batches and the workflows' runs, each with a page of its own.
- Forgetting a failed job or a selection of them, cancelling a batch or a run and retrying a run, for the users who manage the queued work. In Go, retrying a failed job, a selection of them and a batch's.
- A Schedule page for an application with a schedule monitor.
- The number of failed jobs, and of scheduled tasks that failed, are late or aren't synced, in the sidebar.
- Every word from one catalog, `lang/en.json`, in each edition, which a Go application translates with `CatalogTranslations`.
- Each check under the name that a panel lists and its grant hooks answer, the same in both editions: `OperationsPolicy` for the three resources and the two pages, and each action's own `authorize`.

### Fixed

- In Go, the Status filter of the workflows' runs reads each status in the request's locale, not always in English: `RunStatus.Label` returns a catalog's `i18n.Label`.
