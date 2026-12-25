# halogen/backup

The application's backups on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over [spatie/laravel-backup](https://spatie.be/docs/laravel-backup). Each monitored destination has a card that says what is wrong with it, and one list has the archives of all of them. **Back up now** makes a backup on the queue, and the page follows it to its end. The [repository's README](../README.md) says what the page does and where the languages differ.

laravel-backup itself dumps the databases, zips and encrypts the files, copies them to your disks, cleans the old ones up, checks their health, and sends the mail, Slack, Discord and webhook notifications. The plugin changes none of it. It shows what `backup:list` and `backup:monitor` say, and adds the button, the download and the delete.

## Installation

```shell
composer require halogen/backup
php artisan vendor:publish --provider="Spatie\Backup\BackupServiceProvider" --tag=backup-config
```

Set `config/backup.php` as [Spatie documents it](https://spatie.be/docs/laravel-backup). The page shows what `monitor_backups` lists, so list each disk that you back up to, and take out the second application of the published file. Install your database's dump tool too, such as `pg_dump`, on the machine that runs the queue.

Say who sees the backups, who makes and deletes them, and who downloads one, in a service provider of your application:

```php
use Illuminate\Support\Facades\Gate;

public function boot(): void
{
    Gate::define('viewBackups', fn (User $user): bool => $user->isAdmin());
    Gate::define('manageBackups', fn (User $user): bool => $user->isAdmin());
    Gate::define('downloadBackups', fn (User $user): bool => $user->isOwner());
}
```

Nobody sees or changes anything until the gate defines them. An archive holds the whole database, of every tenant.

Then add the plugin to the panel, in its provider:

```php
use Halogen\Backup\Backup;

return Panel::make('admin')
    ->databaseNotifications()
    ->plugins([Backup::make()->navigationGroup('Administration')]);
```

**Back up now** tells who pressed it how it went under the bell, so the panel keeps [database notifications](https://halogenhq.dev/php/docs/0.x/panels/notifications).

## The queue

**Back up now** runs on the `backups` queue, where a long backup holds up no other job. Run a worker for it beside your others:

```shell
php artisan queue:work --queue=backups
```

A backup may take six hours. Laravel hands a job out again once the `retry_after` of its connection has passed, so set that in `config/queue.php` above the longest backup, with `timeout()` below it:

```php
Backup::make()->timeout(1800)
```

Laravel's default `retry_after` is 90 seconds. While it is below the timeout, the panel refuses to start with `APP_DEBUG` on, and `halogen:doctor` warns.

The panel and the workers share the default cache store, such as `database` or `redis`. It keeps the reading of the disks, the last failure and the locks.

## Settings

| Setter | What it does |
|---|---|
| `navigationGroup('Administration')` | Files the page in your sidebar group |
| `cluster(BackOfficeCluster::class)` | Files it in your cluster instead |
| `timeout(1800)` | Stops a **Back up now** that takes longer, in seconds |

## Schedule the backups

```php
use Illuminate\Support\Facades\Schedule;

Schedule::command('backup:clean')->daily()->at('01:00');
Schedule::command('backup:run --isolated')->daily()->at('01:30');
Schedule::command('backup:monitor')->daily()->at('09:00');
```

With `--isolated` a scheduled backup and **Back up now** don't run at once. Laravel keeps that lock for an hour at most. `backup:clean` deletes the old archives, so schedule it wherever people press the button.

## What stays in the log

The page says that a disk can't be read, that a check of your own fails or that a run failed, and leaves the reason to your application's log. An error may quote a disk's address or a dump's output. The disks' keys and the password of the archives show nowhere.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and your translation in your application's `lang/<locale>.json`, which comes before the plugin's:

```json
{
    "Back up now": "Hacer una copia ahora"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. One without a translation shows in English.

## Compatibility

| halogen/halogen | halogen/backup |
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
DB_CONNECTION=pgsql DB_DATABASE=backup vendor/bin/phpunit
```

The tests run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
