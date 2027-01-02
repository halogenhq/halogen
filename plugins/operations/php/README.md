# Halogen Operations for Laravel PHP

See the queues, failed jobs, finished jobs, batches and scheduled tasks of your application in your [Halogen](https://halogenhq.dev) panel, and start the tasks that you name from it.

## Install

You need Halogen at the same version.

```shell
composer require halogen/operations
```

Say who may see the queued work and who may change it, in a service provider:

```php
use Illuminate\Support\Facades\Gate;

public function boot(): void
{
    Gate::define('viewOperations', fn (User $user): bool => $user->isStaff());
    Gate::define('manageOperations', fn (User $user): bool => $user->isAdmin());
}
```

Nobody sees the pages until you define them. The queues serve every tenant, so allow only your own staff.

Add the plugin to the panel, in its provider:

```php
use Halogen\Operations\Operations;

return Panel::make('admin')
    ->plugins([Operations::make()]);
```

Run `php artisan migrate`. It creates `halogen_operations_runs`, where the plugin keeps the finished jobs and the runs of your tasks.

A Laravel application starts with the tables of the failed jobs and the batches. If yours doesn't have them, run `php artisan make:queue-failed-table` and `php artisan make:queue-batches-table` before you migrate.

## The pages

| Page | What you see and do |
|---|---|
| Queues | How many jobs wait, are delayed and are running on each queue, on any of Laravel's queue drivers. It refreshes every 10 seconds |
| Failed jobs | The jobs that failed for good. Open one to see its error. Retry or delete one, or a selection |
| Finished jobs | The jobs that ended, with how long each took. [Turn it on](#finished-jobs) first |
| Batches | Each batch's progress and failed jobs. Cancel a batch, or retry its failed jobs |
| Schedule | Each scheduled task, with its last run, its next run and whether it's healthy. Open one to see its newest runs. [Turn it on](#the-schedule-page) first |
| Tasks | The work that you name, each with a button that starts it, its last run and who started it. Open one to see its newest runs. [Name a task](#tasks) first |

The sidebar shows the number of failed jobs, and of scheduled tasks that failed or are late.

- A retry puts the job back on its own queue with all its tries. If two people retry one job at once, it's queued once.
- Cancelling a batch stops only the jobs that [check for it](https://laravel.com/docs/queues#cancelling-batches).
- Laravel cancels a batch when a job fails, unless the batch [allows failures](https://laravel.com/docs/queues#allowing-failures). A job with the `SkipIfBatchCancelled` middleware does nothing in a cancelled batch, even when you retry it.

A job's payload never shows, since it may hold a token or a customer's data. An error can quote it, so it shows only on the page of its own job.

## Options

| Setter | What it does |
|---|---|
| `queues(['redis:mail', 'redis:images'])` | Shows these queues too, named as in `queue:monitor`. Without it, the page shows only the default connection's own queue |
| `finishedJobs()` | Keeps the jobs that end, and adds the Finished jobs page |
| `finishedJobsRetention(days: 30)` | Keeps them for this many days instead of 7 |
| `withoutFinishedJobs([CountView::class])` | Leaves out these jobs |
| `tasks([RebuildSearchIndex::class])` | Adds the Tasks page, with these tasks |
| `queuingTasks([SendReminders::class])` | Adds [tasks that only put jobs on a queue](#tasks) |
| `scheduleMonitor()` | Adds the Schedule page |
| `horizon()` | Leaves out Queues, Failed jobs and Batches, for an application with [Horizon](#with-horizon) |
| `navigationGroup('Administration')` | Puts the pages in this sidebar group instead of Operations |
| `cluster(BackOfficeCluster::class)` | Puts them in your cluster |

## Finished jobs

Laravel forgets a job once it succeeds. `finishedJobs()` keeps one row for each job that ends on a worker, and for each action that a panel runs on the queue:

```php
Operations::make()
    ->finishedJobs()
    ->finishedJobsRetention(days: 30)
    ->withoutFinishedJobs([CountView::class])
```

- A row holds the job's name, queue, connection and attempts, how it ended and how long it took. For a panel's action, it also holds the key of the user who started it. It never holds the payload, the input, the output or the error.
- An export or an import shows as its jobs: a large export has one for each part of its file.
- A failed job opens its page under Failed jobs, for as long as that page has it.
- Each job writes a row, so leave out the small jobs that run all day. Name each one by its class, or by what its `displayName()` returns.
- [`halogen:prune`](https://halogenhq.dev/php/docs/0.x/production/queues-and-files) deletes the old rows. The panel runs it every hour.
- If two panels have the plugin, they share the rows, and the shorter time applies.
- Jobs on the `sync`, `deferred` and `background` connections aren't kept.
- A job whose model is gone reads "Succeeded", since Laravel doesn't tell it from one that ran.
- A job that a worker stops at its timeout has no duration.

## Tasks

A task is work that your staff starts by hand, such as rebuilding a search index. Write it as a queued action on the plugin's `Task`:

```php
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Operations\Task;

/** @extends Action<Task> */
final class RebuildSearchIndex extends Action
{
    public function ability(): string
    {
        return 'rebuild-search-index';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Rebuild the search index'))
            ->requiresConfirmation()
            ->modalDescription(__('Takes a few minutes'))
            ->queue('search')
            ->withoutOverlapping();
    }

    public function handle(Task $task): ActionResult
    {
        RebuildIndex::dispatchSync();

        return ActionResult::success(__('The search index is rebuilt'));
    }
}
```

Define its ability in your gate, then give the task to the plugin:

```php
Gate::define('rebuild-search-index', fn (User $user): bool => $user->isAdmin());

Operations::make()->tasks([RebuildSearchIndex::class])
```

- The action's ability says who starts the task. `manageOperations` has no say in it.
- The page shows the runs of the panel and the tenant that the user has open.
- A task's runs are kept for a year, with or without `finishedJobs()`.
- If the task only puts jobs on a queue, add it with `queuingTasks()`. Its runs then read "Queued" instead of "Succeeded".
- A task must run on the queue, so the panel needs [database notifications](https://halogenhq.dev/php/docs/0.x/panels/notifications).

## The Schedule page

The page uses Spatie's [laravel-schedule-monitor](https://github.com/spatie/laravel-schedule-monitor), which records each run of a task:

```shell
composer require spatie/laravel-schedule-monitor
php artisan vendor:publish --provider="Spatie\ScheduleMonitor\ScheduleMonitorServiceProvider" --tag="schedule-monitor-migrations"
php artisan migrate
php artisan schedule-monitor:sync
```

Then add the page with `Operations::make()->scheduleMonitor()`.

Run `schedule-monitor:sync` after each deploy. Until then, a task shows as "Not synced".

## With Horizon

If [Horizon](https://laravel.com/docs/horizon) runs all your queues, let its dashboard show them, and link to it from the panel:

```php
use Halogen\Navigation\NavigationItem;
use Halogen\Schema\Icon;

return Panel::make('admin')
    ->plugins([Operations::make()->horizon()->scheduleMonitor()])
    ->navigationItems([
        NavigationItem::make('Horizon')
            ->url('/horizon')
            ->icon(Icon::Layers)
            ->visibleFor('viewHorizon')
            ->openUrlInNewTab(),
    ]);
```

Finished jobs, Schedule and Tasks work beside Horizon, each once you turn it on.

Keep the plugin's pages if another driver than Redis runs some of your queues, or if your panel's users can't open Horizon.

## Roles

If you give abilities to roles with [Halogen Permissions](https://halogenhq.dev/plugins/permissions), these are the plugin's. The gate still has to allow the user too.

| Ability | Allows | Your gate's ability |
|---|---|---|
| `Gate::view_operations` | Opening Queues | `viewOperations` |
| `OperationsPolicy::view_any` | Opening the other pages | `viewOperations` |
| `OperationsPolicy::view` | Opening a job, a batch or a task, with its errors | `viewOperations` |
| `OperationsPolicy::delete` | Deleting failed jobs | `manageOperations` |
| `OperationsPolicy::retry` | Retrying a failed job, or a batch's | `manageOperations` |
| `OperationsPolicy::cancel` | Cancelling a batch | `manageOperations` |

Each of your tasks is in the list as the ability that its action asks for, such as `Gate::rebuild_search_index`.

If your panel has an [activity log](https://halogenhq.dev/php/docs/0.x/resources/activity-log), it records who did each of these.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys):

```json
{
    "Failed jobs": "Trabajos fallidos"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- The `sync`, `deferred` and `background` connections keep no jobs, so they have no card.
- If your batches are in DynamoDB, the page lists the newest 500.

## Compatibility

The plugin has the version of the Halogen that it needs. Its first releases have their own:

| halogen/halogen | halogen/operations |
|---|---|
| 0.7 | 0.3 |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
