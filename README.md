# halogen-operations

What an application does outside its requests, in a [Halogen](https://github.com/halogenhq/halogen) panel, for Laravel for Rust and Laravel for Go. A group of the sidebar has five pages:

| Page | What it shows |
|---|---|
| Queues | How many jobs wait, are delayed and run on the default connection's queue and on each queue that the plugin names, and how long the oldest has waited, read again every 10 seconds |
| Failed jobs | The jobs that failed for good, with their error on their own page, to forget or to queue again |
| Batches | Each batch's progress and failed jobs, to cancel |
| Workflows | The newest runs of the durable workflows with their steps, to retry or cancel |
| Schedule | The health, the last run and the next one of each scheduled task, when the application has a [schedule monitor](#the-schedule) |

The sidebar counts the failed jobs, and the scheduled tasks that failed, are late or aren't synced.

| Edition | Package |
|---|---|
| [Laravel for Rust](rust/README.md) | `halogen-operations` |
| [Laravel for Go](go/README.md) | `github.com/halogenhq/halogen-operations/go` |

Neither package has a release yet. An edition's README has its installation from this repository, its settings and its tests.

The plugin draws with Halogen's own pages, widgets and tables, so it has no frontend of its own and runs on every renderer. Every word that it shows is a key of its catalog, `lang/en.json` and `lang/vi.json` in each edition, which say the same where they share a key.

## Who sees it

A queue and its workflows serve every tenant of an application, so the pages show all of them. Open the plugin to your own staff, never to a tenant's administrators. Seeing the work and changing it are two abilities: a retry runs work again.

The panel lists the plugin's checks, and its grant hooks answer them, under the same names in both editions:

| Ability | What it decides |
|---|---|
| `OperationsPolicy::view_any` | Opening the pages and the lists |
| `OperationsPolicy::view` | Opening a job, a batch or a run, with its error |
| `OperationsPolicy::create`, `OperationsPolicy::update` | Nothing that the plugin offers: they deny every user |
| `OperationsPolicy::delete` | Forgetting a failed job or a selection of them |
| `CancelBatch::authorize` | Cancelling a batch |
| `RetryRun::authorize`, `CancelRun::authorize` | Retrying and cancelling a run |

A job's payload, a workflow's input and what either returns show nowhere, since they may hold a reset link, a token or a customer's data. An error may quote them, so it shows on the page of its job or its run alone.

In a panel with an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), the log keeps who forgot a failed job, who cancelled a batch or a run, and who retried one. The entries of a forgotten job, or of a pruned batch or run, show to whoever may list them.

## The Queues page

A card counts the jobs that wait, those delayed and those running, for the default connection's own queue and for each that the plugin names, as each connection's driver counts them. It says when the oldest waiting job was queued, in the reader's locale and time zone, where the driver knows: the database and Redis do, SQS doesn't. A connection whose driver keeps no jobs, `sync` or `discard`, has no card of its own. SQS counts its messages approximately, which the card says. A queue that can't be read has a red card that says so, and the log has its error, once an hour while it stays unreadable.

## Where the editions differ

| | Rust | Go |
|---|---|---|
| A failed job | Shows its `queue:retry` command, until Laravel for Rust has [a public retry](https://github.com/laravel/rust-framework/issues/1235) | Retry, one or a selection |
| A batch's failed jobs | Shows the batch's `queue:retry-batch` command | Retry failed jobs |
| The abilities | [Those above](#who-sees-it) | Those above, and the retries' `RetryJob::authorize`, `RetryJobs::authorize` and `RetryBatch::authorize` |
| A batch's progress | As laravel-rust rounds it, 0% for an empty batch | As Laravel for Go truncates it, 100% for an empty batch |
| The scheduled tasks | Until `schedule-monitor:sync` has synced every task, every task is "Not synced", since laravel-schedule-monitor answers for none while one is missing ([spatie/laravel-schedule-monitor-rust#18](https://github.com/spatie/laravel-schedule-monitor-rust/issues/18)) | Each task by itself |
| The schedule on MySQL and MariaDB | Installs | laravel-schedule-monitor-go's migration fails there ([spatie/laravel-schedule-monitor-go#2](https://github.com/spatie/laravel-schedule-monitor-go/issues/2)), and the [Go README](go/README.md#the-schedule-page) has the way around it |
| The tasks that the monitor follows | The ones that the application gives its `ScheduleMonitor` | Every named task of the application's schedule, Halogen's own among them |
| Another language than English and Vietnamese | Waits on [laravel/rust-framework#1293](https://github.com/laravel/rust-framework/issues/1293) | The application gives the plugin's catalog each locale's messages, as the [Go README](go/README.md#languages) shows |

After an outage, hundreds of jobs fail at once, so both editions forget a selection of them, and Go retries one. Forgetting a selection asks to confirm it with its count, and the activity log keeps an entry for each job.

The run of a panel's own import has neither Retry nor Cancel, and its page says so: its owner resumes it from the panel's notifications, which check that the import's file is still kept.

## The schedule

The Schedule page reads Spatie's schedule monitor, [for Rust](https://spatie.be/docs/laravel-schedule-monitor-rust) or [for Go](https://github.com/spatie/laravel-schedule-monitor-go), which records each run of a task. Until `schedule-monitor:sync` has run, the page says which tasks aren't synced.

## Releases

A tag `vX.Y.Z` releases the crate and the Go module at that version, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the edition's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
