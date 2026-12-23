# halogen-operations

What an application does outside its requests, in a [Halogen](https://github.com/halogenhq/halogen) panel, for Laravel Rust, Laravel Go and Laravel PHP. A group of the sidebar has these pages:

| Page | What it shows |
|---|---|
| Queues | How many jobs wait, are delayed and run on the default connection's queue and on each queue that the plugin names, and how long the oldest has waited, read again every 10 seconds |
| Failed jobs | The jobs that failed for good, with their error on their own page, to forget or to queue again |
| Batches | Each batch's progress and failed jobs, to cancel |
| Workflows | In Rust and Go, the newest runs of the durable workflows with their steps, to retry or cancel |
| Schedule | The health, the last run and the next one of each scheduled task, when the application has a [schedule monitor](#the-schedule) |

The sidebar counts the failed jobs, and the scheduled tasks that failed or are late, with those that aren't synced in Rust and Go.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-operations` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-operations/go` |
| [Laravel PHP](php/README.md) | `halogen/operations` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5. The PHP package waits for the first release of Halogen for Laravel PHP.

```shell
cargo add halogen-operations
go get github.com/halogenhq/halogen-operations/go
composer require halogen/operations
```

Each language's README has its settings and its tests.

The plugin draws with Halogen's own pages, widgets and tables, so it has no frontend of its own and runs on every renderer. It speaks English and Vietnamese, with the same translation of a text in each language.

## Who sees it

A queue and its workflows serve every tenant of an application, so the pages show all of them. Open the plugin to your own staff, never to a tenant's administrators. Seeing the work and changing it are two abilities: a retry runs work again.

In Rust and Go the user's model answers. The panel lists the plugin's checks, and its grant hooks answer them, under these names:

| Ability | What it decides |
|---|---|
| `OperationsPolicy::view_any` | Opening the pages and the lists |
| `OperationsPolicy::view` | Opening a job, a batch or a run, with its error |
| `OperationsPolicy::create`, `OperationsPolicy::update` | Nothing that the plugin offers: they deny every user |
| `OperationsPolicy::delete` | Forgetting a failed job or a selection of them |
| `CancelBatch::authorize` | Cancelling a batch |
| `RetryRun::authorize`, `CancelRun::authorize` | Retrying and cancelling a run |

In PHP the application's gate answers `viewOperations` and `manageOperations`.

A job's payload, a workflow's input and what either returns show nowhere, since they may hold a reset link, a token or a customer's data. An error may quote them, so it shows on the page of its job or its run alone.

In a panel with an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), the log keeps who forgot a failed job, who cancelled a batch or a run, and who retried one. The entries of a forgotten job, or of a pruned batch or run, show to whoever may list them.

## The Queues page

A card counts the jobs that wait, those delayed and those running, for the default connection's own queue and for each that the plugin names, as each connection's driver counts them. It says when the oldest waiting job was queued, in the reader's locale and time zone, where the driver knows: the database and Redis do, SQS doesn't. A connection whose driver keeps no jobs, such as `sync`, has no card of its own. SQS counts its messages approximately, which the card says. A queue that can't be read has a red card that says so, and the log has its error, once an hour while it stays unreadable.

## Where the languages differ

| | Rust | Go | PHP |
|---|---|---|---|
| A failed job | Shows its `queue:retry` command, until Laravel Rust has [a public retry](https://github.com/laravel/rust-framework/issues/1235) | Retry, one or a selection | Retry, one or a selection |
| A batch's failed jobs | Shows the batch's `queue:retry-batch` command | Retry failed jobs | Retry failed jobs, in a cancelled batch too, since Laravel PHP cancels a batch at its first failure |
| The abilities | [Those above](#who-sees-it) | Those above, and the retries' `RetryJob::authorize`, `RetryJobs::authorize` and `RetryBatch::authorize` | The gate's two |
| A batch's progress | As laravel-rust rounds it, 0% for an empty batch | As Laravel Go truncates it, 100% for an empty batch | As Laravel PHP rounds it, 0% for an empty batch |
| The tasks that the monitor follows | The ones that the application gives its `ScheduleMonitor` | Every named task of the application's schedule, Halogen's own among them | Every task of the application's schedule that the monitor can name |
| A task that isn't synced | On the page and in the sidebar's count | On the page and in the sidebar's count | On the page alone, since Laravel PHP loads the schedule only with the console |
| Workflows | Laravel Rust's | Laravel Go's | None, since Laravel PHP has no durable workflows |
| Beside [Horizon](https://laravel.com/docs/horizon) | | | [`horizon()`](php/README.md#beside-horizon) leaves it the queues, the failed jobs and the batches |

After an outage, hundreds of jobs fail at once, so every language forgets a selection of them, and Go and PHP retry one. Forgetting a selection asks to confirm it with its count, and the activity log keeps an entry for each job.

The run of a panel's own import has neither Retry nor Cancel, and its page says so: its owner resumes it from the panel's notifications, which check that the import's file is still kept.

## The schedule

The Schedule page reads Spatie's schedule monitor, [for Rust](https://spatie.be/docs/laravel-schedule-monitor-rust), [for Go](https://github.com/spatie/laravel-schedule-monitor-go) or [for PHP](https://github.com/spatie/laravel-schedule-monitor), which records each run of a task. Until `schedule-monitor:sync` has run, the page says which tasks aren't synced.

## Releases

A tag `vX.Y.Z` releases the crate at that version, tags the Go module `go/vX.Y.Z` and is the PHP package's version on Packagist, once `CHANGELOG.md` has a section of it, the crate's manifest is at it, the crate and the module build and `composer.json` requires a release of Halogen.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose), and [Packagist's](https://packagist.org/apidoc#list-security-advisories) for a PHP package, which takes the advisory that the repository publishes on GitHub.

## License

Licensed under the [MIT license](LICENSE).
