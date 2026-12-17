# halogen-operations

What an application does outside its requests, in a [Halogen](https://github.com/halogenhq/halogen) panel, for Laravel for Rust and Laravel for Go. A group of the sidebar has five pages:

| Page | What it shows |
|---|---|
| Queues | How many jobs wait, are delayed and run on each queue, and how long the oldest has waited, read again every 10 seconds |
| Failed jobs | The jobs that failed for good, with their error, to forget or to queue again |
| Batches | Each batch's progress and failed jobs, with a cancel |
| Workflows | The runs of the durable workflows with their steps, to retry or cancel |
| Schedule | The health, the last run and the next one of each scheduled task, when the application has a [schedule monitor](#the-schedule) |

The sidebar counts the failed jobs and the tasks that failed or are late.

| Edition | Package |
|---|---|
| [Laravel for Rust](rust/README.md) | `halogen-operations` |
| [Laravel for Go](go/README.md) | `github.com/halogenhq/halogen-operations/go` |

Neither package has a release yet. An edition's README has its installation from this repository, its settings and its tests.

The plugin draws with Halogen's own pages, widgets and tables, so it has no frontend of its own and runs on every renderer.

## Who sees it

A queue and its workflows serve every tenant of an application, so the pages show all of them. Open the plugin to your own staff, never to a tenant's administrators.

A job's payload, a workflow's input and what either returns show nowhere, since they may hold a reset link, a token or a customer's data. An error may quote them, so it shows on the page of its job or its run alone.

In a panel with an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), it shows who cancelled a batch or a run, and who retried one.

## What an edition can retry

| | Rust | Go |
|---|---|---|
| A failed job | Shows its `queue:retry` command, until Laravel for Rust has [a public retry](https://github.com/laravel/rust-framework/issues/1235) | Retry, one or a selection |
| A batch's failed jobs | Shows the batch's `queue:retry-batch` command | Retry failed jobs |
| A workflow's run | Retry | Retry |

The run of a panel's own import has neither Retry nor Cancel. Its owner resumes it from the panel's bell, which checks that the file is still kept.

## The schedule

The Schedule page reads Spatie's schedule monitor, [for Rust](https://spatie.be/docs/laravel-schedule-monitor-rust) or [for Go](https://github.com/spatie/laravel-schedule-monitor-go), which records each run of a task. Until `schedule-monitor:sync` has run, the page says which tasks aren't synced.

## Releases

A tag `vX.Y.Z` releases the crate, once `CHANGELOG.md` has a section of the version, the manifest is at it and the crate builds. The Go module takes part once Halogen's Go edition has a release.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the edition's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
