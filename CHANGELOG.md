# Changelog

All notable changes to `halogen-operations` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- A Queues page with a card for each queue, and the lists of the failed jobs, the batches and the workflows' runs, each with a page of its own.
- Forgetting a failed job, cancelling a batch or a run and retrying a run, for the users who manage the queued work. In Go, retrying a failed job, a selection of them and a batch's.
- A Schedule page for an application with a schedule monitor.
- The number of failed jobs, and of scheduled tasks that failed or are late, in the sidebar.

### Fixed

- In Rust, the schedule monitor's service provider registers beside another Spatie package, whether the application or another plugin brings it.
