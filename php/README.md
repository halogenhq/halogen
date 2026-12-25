# halogen/health

The application's health checks on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-health](https://spatie.be/docs/laravel-health). Each check has a card with its last result, a table keeps the runs before it, and **Run checks** runs them again. The sidebar counts the checks that need attention, and so does a card on the home dashboard.

## Installation

Install the package, and publish laravel-health's migration if your application hasn't yet:

```shell
composer require halogen/health
php artisan vendor:publish --tag="health-migrations"
php artisan migrate
```

Register your checks and say who sees the results, which name your services and may quote their errors, and who runs the checks, in a service provider of your application:

```php
use Illuminate\Support\Facades\Gate;
use Spatie\Health\Checks\Checks\DebugModeCheck;
use Spatie\Health\Checks\Checks\UsedDiskSpaceCheck;
use Spatie\Health\Facades\Health;

public function boot(): void
{
    Health::checks([
        DebugModeCheck::new(),
        UsedDiskSpaceCheck::new(),
    ]);

    Gate::define('viewHealth', fn (User $user): bool => $user->isAdmin());
    Gate::define('runHealthChecks', fn (User $user): bool => $user->isAdmin());
}
```

Nobody sees the results or runs the checks until the gate defines both. The checks are the whole application's, whatever the panel's tenant, so allow your own staff, never a tenant's admin.

Then add the plugin to the panel, in its provider:

```php
use Halogen\Health\Health;

return Panel::make('admin')
    ->plugins([Health::make()->navigationGroup('Administration')]);
```

The plugin's card shows on the panel's home dashboard. A panel without one has the page alone.

## Schedule the checks

The page shows what the last run found. Schedule the runs in `routes/console.php`:

```php
use Illuminate\Support\Facades\Schedule;
use Spatie\Health\Commands\RunHealthChecksCommand;

Schedule::command(RunHealthChecksCommand::class)->everyMinute();
```

The queue's and the schedule's checks read heartbeats, whose commands laravel-health's [documentation](https://spatie.be/docs/laravel-health) lists.

## Run the checks from the page

**Run checks** runs every check and keeps the run, as `health:check` does, and sends the same notifications. The checks run in the request, so keep them short. Each user runs them five times a minute at most, and a sixth run waits with a toast that says how long. A run while the checks are paused says so, and runs nothing. A run that fails, such as one whose store refuses its results, is reported to your application's exception handler, and its toast says that the checks didn't finish.

## Configuration

laravel-health reads its settings from `config/health.php`, which `php artisan vendor:publish --tag="health-config"` writes.

The table of runs reads `health_check_result_history_items`, the table of laravel-health's database store, which is its first store unless you configure others, and keeps five days. With stores of your own and none of them the database store, the table is empty, and the cards show what your first store holds.

`Health::make()->cluster(OperationsCluster::class)` files the page in a cluster instead of a sidebar group. A home dashboard leaves the card out with `withoutPanelWidgets()`, which returns `[HealthSummary::class]`.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and your translation in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys), which come before the plugin's:

```json
{
    "Run checks": "Ejecutar comprobaciones"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. One without a translation shows in English.

A check that laravel-health builds in shows its name and what it finds in the reader's language, such as **Disk space used** and **The disk is almost full (82% used).** for `UsedDiskSpaceCheck`. A check that you label shows its label. A check of your own, and the checks of Ping, Meilisearch and Reverb, show what they find in their own words.

## Compatibility

| halogen/halogen | halogen/health |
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
DB_CONNECTION=pgsql DB_DATABASE=health vendor/bin/phpunit
```

The tests run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
