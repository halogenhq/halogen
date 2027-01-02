# Halogen Operations for Laravel Go

See the queues, failed jobs, finished jobs, batches, workflows and scheduled tasks of your application in your [Halogen](https://halogenhq.dev) panel, and start the tasks that you name from it.

## Install

You need Halogen at the same version.

```shell
go get github.com/halogenhq/halogen-operations/go
```

Say who may see the pages, and who may retry, cancel and delete:

```go
func (u User) CanViewOperations() bool   { return u.IsStaff() }
func (u User) CanManageOperations() bool { return u.IsAdmin() }
```

The pages show the work of every tenant, so allow only your own staff.

Add the plugin to the panel, in `admin/panel.go`:

```go
import operations "github.com/halogenhq/halogen-operations/go"

halogen.NewPanel("admin", viewPanel).
	Plugins(operations.New[models.User]())
```

Run `laravel migrate`. It creates `halogen_operations_runs`, where the plugin keeps the finished jobs and the runs of your tasks. The other pages read the tables that your application has already.

## The pages

| Page | What you see and do |
|---|---|
| Queues | How many jobs wait, are delayed and are running on each queue, and when the oldest one was queued. It refreshes every 10 seconds |
| Failed jobs | The jobs that failed for good. Open one to see its error. Retry or delete one, or a selection |
| Finished jobs | The jobs that ended, with how long each took. [Turn it on](#finished-jobs) first |
| Batches | Each batch's progress and failed jobs. Cancel a batch, or retry its failed jobs. A cancelled batch can't be retried |
| Workflows | The newest 500 runs, with their steps. Retry or cancel one |
| Schedule | Each scheduled task, with its last run, its next run and whether it's healthy. Open one to see its newest runs. [Turn it on](#the-schedule-page) first |
| Tasks | The work that you name, each with a button that starts it, its last run and who started it. Open one to see its newest runs. [Name a task](#tasks) first |

The sidebar shows the number of failed jobs, and of scheduled tasks that failed or are late.

- A queue that can't be read has a red card. Your application's log has the error.
- SQS gives estimated counts, and doesn't tell when the oldest job was queued. The `sync` and `discard` connections keep no jobs, so they have no card.
- The run of a panel's own import has no **Retry** or **Cancel**. Its owner resumes it from the panel's notifications.

A job's payload and a workflow's input and output never show, since they may hold a token or a customer's data. An error can quote them, so it shows only on the page of its own job or run.

## Options

| Setter | What it does |
|---|---|
| `Queues(operations.Queue{Connection: "redis", Name: "mail"})` | Shows these queues too. Without it, the page shows only the default connection's own queue |
| `FinishedJobs()` | Keeps the jobs that end, and adds the Finished jobs page |
| `FinishedJobsRetention(30 * 24 * time.Hour)` | Keeps them for this long instead of a week |
| `WithoutFinishedJobs("views.count")` | Leaves out the jobs with these names |
| `Tasks(operations.NewTask(RebuildSearchIndex{}))` | Adds the Tasks page, with these tasks |
| `ScheduleMonitor(configure)` | Adds the Schedule page |
| `NavigationGroup("Administration")` | Puts the pages in this sidebar group instead of Operations |
| `Cluster(cluster)` | Puts them in your cluster |

## Finished jobs

Laravel forgets a job once it succeeds. `FinishedJobs()` keeps one row for each job that ends on a worker, and for each action that a panel runs on the queue:

```go
operations.New[models.User]().
	FinishedJobs().
	FinishedJobsRetention(30 * 24 * time.Hour).
	WithoutFinishedJobs("views.count")
```

- A row holds the job's name, queue, connection and attempts, how it ended and how long it took. For a panel's action, it also holds the key of the user who started it. It never holds the payload, the input, the output or the error.
- An export or an import shows as its jobs: a large export has one for each part of its file.
- A failed job opens its page under Failed jobs, for as long as that page has it.
- Each job writes a row, so leave out the small jobs that run all day. Name each one as the page shows it: what its `JobName` returns, or its type with its package, such as `example.com/shop/jobs.CountView`.
- [`halogen:prune`](https://halogenhq.dev/go/docs/0.x/production/queues-and-files) deletes the old rows. The panel runs it every hour.
- If two panels have the plugin, they share the rows, and the shorter time applies.
- Jobs on the `sync` connection aren't kept.

## Tasks

A task is work that your staff starts by hand, such as rebuilding a search index. Write it as a queued action on the plugin's `Task`:

```go
type RebuildSearchIndex struct{}

func (RebuildSearchIndex) Definition(d *action.Definition[operations.Task, struct{}]) *action.Definition[operations.Task, struct{}] {
	return d.Label("Rebuild the search index").
		RequiresConfirmation().
		ModalDescription("Takes a few minutes").
		Queue("search").
		WithoutOverlapping()
}

func (RebuildSearchIndex) Authorize(_ context.Context, user *models.User, _ *operations.Task) error {
	return auth.Allow(user.IsAdmin())
}

func (RebuildSearchIndex) Handle(ctx context.Context, _ *operations.Task, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := search.Rebuild(ctx); err != nil {
		return nil, err
	}

	return action.Success("The search index is rebuilt"), nil
}
```

Then give it to the plugin:

```go
operations.New[models.User]().Tasks(operations.NewTask(RebuildSearchIndex{}))
```

- The action's `Authorize` says who starts the task. `CanManageOperations` has no say in it.
- The page shows the runs of the panel and the tenant that the user has open.
- A task's runs are kept for a year, with or without `FinishedJobs()`.
- If the task only puts jobs on a queue, add it with `operations.NewTask(..).Queuing()`. Its runs then read "Queued" instead of "Succeeded".
- A task must run on the queue, so the panel needs [database notifications](https://halogenhq.dev/go/docs/0.x/panels/notifications). The application doesn't start with a task that runs in the request.

## The Schedule page

Call `ScheduleMonitor()` on the plugin. It installs Spatie's [schedule monitor](https://github.com/spatie/laravel-schedule-monitor-go), which records each run of a task, so don't list that package yourself. The page follows every named task of your `Options.Schedule`, and Halogen's own tasks.

Run `laravel migrate` to create its tables, and `schedule-monitor:sync` after each deploy. Until then, a task shows as "Not synced".

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel.AuthorizeFunc`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `OperationsPolicy::view_any` | Opening the pages | `CanViewOperations` |
| `OperationsPolicy::view` | Opening a job, a batch, a run or a task, with its errors | `CanViewOperations` |
| `OperationsPolicy::delete` | Deleting failed jobs | `CanManageOperations` |
| `RetryJob::authorize` | Retrying a failed job | `CanManageOperations` |
| `RetryJobs::authorize` | Retrying a selection of them | `CanManageOperations` |
| `RetryBatch::authorize` | Retrying a batch's failed jobs | `CanManageOperations` |
| `CancelBatch::authorize` | Cancelling a batch | `CanManageOperations` |
| `RetryRun::authorize` | Retrying a workflow run | `CanManageOperations` |
| `CancelRun::authorize` | Cancelling a workflow run | `CanManageOperations` |

Each of your tasks is in the list as its own ability, such as `RebuildSearchIndex::authorize`.

`OperationsPolicy::create` and `OperationsPolicy::update` are in the list too, but nothing uses them.

If your panel has an [activity log](https://halogenhq.dev/go/docs/0.x/resources/activity-log), it records who did each of these.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/go/docs/0.x/localization):

```json
{
    "Failed jobs": "Trabajos fallidos"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- Workflow runs older than the newest 500 aren't listed. Run `laravel workflow:list` to see them.
- A scheduled task's page reads the task's whole log. Schedule `schedule-monitor:prune`, which keeps the last 30 days.

## Compatibility

The plugin has the version of the Halogen that it needs. Its first releases have their own:

| halogen | halogen-operations |
|---|---|
| 0.7 | 0.3 |
| 0.6 | 0.2 |
| 0.5 | 0.1 |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
