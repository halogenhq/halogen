# halogen/operations

What an application does outside its requests, in a [Halogen](https://github.com/halogenhq/halogen) panel: how much waits on its queues, the jobs that failed for good, the batches and the scheduled tasks. The [repository's README](../README.md) says what each page shows, what it keeps out and where the languages differ.

## Installation

```shell
composer require halogen/operations
```

Say who sees the queued work and who changes it, in a service provider of your application:

```php
use Illuminate\Support\Facades\Gate;

public function boot(): void
{
    Gate::define('viewOperations', fn (User $user): bool => $user->isStaff());
    Gate::define('manageOperations', fn (User $user): bool => $user->isAdmin());
}
```

Nobody sees or changes anything until the gate defines both. The queue serves every tenant, so allow your own staff, never a tenant's admin. `manageOperations` retries and forgets a failed job, retries a batch's failed jobs and cancels a batch, for those who also have `viewOperations`.

Then add the plugin to the panel, in its provider:

```php
use Halogen\Operations\Operations;

return Panel::make('admin')
    ->plugins([Operations::make()]);
```

The pages read what Laravel keeps, through its own drivers:

| Page | Reads |
|---|---|
| Queues | Your connections in `config/queue.php`, on any of Laravel's queue drivers |
| Failed jobs | `queue.failed`: a table, a file or DynamoDB |
| Batches | `queue.batching`: a table, or the newest 500 batches in DynamoDB |

A new Laravel application has the tables. An older one makes them with `php artisan make:queue-failed-table` and `php artisan make:queue-batches-table`. A retry holds one of your cache's [atomic locks](https://laravel.com/docs/cache#atomic-locks).

## Settings

| Setter | What it does |
|---|---|
| `navigationGroup('Administration')` | Files the pages in your sidebar group, in place of Operations |
| `cluster(BackOfficeCluster::class)` | Files them in your cluster |
| `queues(['redis:mail', 'redis:images'])` | Counts the jobs of these queues too, beside the default connection's own. Each is named as `queue:monitor` names it |
| `scheduleMonitor()` | Adds the [Schedule page](#the-schedule-page) |
| `horizon()` | Leaves the queues, the failed jobs and the batches to [Horizon](#beside-horizon) |

## Beside Horizon

[Horizon](https://laravel.com/docs/horizon) has a dashboard for the queues that it runs on Redis: the workload and the wait of each queue, its workers, the throughput and the run times, the pending and completed jobs, the tags, the failed jobs with a retry, and the batches with a retry of their failed jobs. The plugin repeats none of the workers, the metrics, the tags or the completed jobs.

If Horizon runs all your queues, leave them to it. The plugin then adds the Schedule page alone, which Horizon doesn't have:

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

Keep the plugin's pages where another driver than Redis runs some of your queues, where the panel's users have no access to Horizon, or where you retry or forget a selection of failed jobs, cancel a batch, or keep who did it in the panel's activity log. Those are what Horizon's dashboard lacks.

## Failed jobs

A retry runs `queue:retry`: the job goes back to its own queue with all its tries, and the failure is forgotten. Two retries of one job at the same time queue it once. A job that can't be queued stays in the list, and your application's exception handler gets the error.

## Batches

Laravel cancels a batch when its first job fails, unless the batch [allows failures](https://laravel.com/docs/queues#allowing-failures). The list shows it as **Cancelled** with its failed jobs, and **Retry failed jobs** still queues them. A job with the `SkipIfBatchCancelled` middleware does nothing in a cancelled batch, so its retry has no effect.

Cancelling a batch stops only the jobs that [check for it](https://laravel.com/docs/queues#cancelling-batches), as in Laravel.

## The Schedule page

The page reads Spatie's [laravel-schedule-monitor](https://github.com/spatie/laravel-schedule-monitor), which records each run of a task:

```shell
composer require spatie/laravel-schedule-monitor
php artisan vendor:publish --provider="Spatie\ScheduleMonitor\ScheduleMonitorServiceProvider" --tag="schedule-monitor-migrations"
php artisan migrate
php artisan schedule-monitor:sync
```

Run `schedule-monitor:sync` in each deployment: until then, a task is **Not synced**. A task is **Late** by the monitor's own rule, once its next run is due and its grace time has passed. The sidebar counts the tasks that failed or are late.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and your translation in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys), which come before the plugin's:

```json
{
    "Failed jobs": "Trabajos fallidos"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. One without a translation shows in English.

## Compatibility

| halogen/halogen | halogen/operations |
|---|---|
| dev-main | dev-main |

## Development

The repository's root holds `composer.json`, which installs into `php/vendor`. No release of Halogen has what the package needs yet, so it reads a checkout of [Halogen's repository](https://github.com/halogenhq/halogen) in `.halogen`, at the commit that the `php` workflow names.

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
DB_CONNECTION=pgsql DB_DATABASE=operations vendor/bin/phpunit
```

The tests run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
