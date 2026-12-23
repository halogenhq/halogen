# halogen-backup

The application's backups on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's laravel-backup for each language: [Rust](https://spatie.be/docs/laravel-backup-rust), [Go](https://spatie.be/docs/laravel-backup-go) and [PHP](https://spatie.be/docs/laravel-backup). Each monitored destination has a card that says what is wrong with it, and one list has the archives of all of them, newest first. **Back up now** makes a whole backup on the `backups` queue, and the page follows it to its end. A scheduled run that failed at night shows there in the morning, and the application's log says why.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-backup` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-backup/go` |
| [Laravel PHP](php/README.md) | `halogen/backup` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5. The PHP package waits for the first release of Halogen for Laravel PHP. The crate takes your database driver's feature.

```shell
cargo add halogen-backup --features database-postgres
go get github.com/halogenhq/halogen-backup/go
composer require halogen/backup
```

Each language's README has its settings and its tests.

The plugin draws with Halogen's own list and widgets, so it has no frontend of its own and runs on every renderer. It speaks English and Vietnamese, the same in each language.

## What the page does

- **A card for each destination** that `backup:monitor` watches: healthy, unhealthy with the checks that failed, or unreachable. It says how old the newest archive is and how much room the archives take, and a destination whose last run failed says when until a run succeeds. It counts the application's own checks that fail, and leaves their messages, the disk's error and the run's to the application's log, where the plugin writes them. The reader's browser writes each size and moment in their locale and time zone.
- **The archives** of every destination in one list, which a search narrows by name, backup or disk. The disks are read once a minute at most, since laravel-backup asks a disk for each archive's size.
- **Back up now** makes a backup on the `backups` queue, one at a time, five an hour at most for each user, with six hours and one try. The panel follows the run, and a database notification tells who pressed it how it went, so the panel keeps database notifications. It takes the lock that `backup:run --isolated` takes, so it never runs beside a scheduled backup, and its notification says when it made none for one. A run that fails is reported to the application's error reporting.
- **The last run** that failed as a whole, scheduled or not, has a card that says when, until a run succeeds. The application's log has its error.
- **A download** streams the archive from its disk, behind an ability of its own and the user's password. A forged key answers `404`: the archive has to be in the listing.
- **A delete** removes an archive, but for the newest of its destination, which the disks are read again for.
- **The sidebar** counts the destinations that the page or `backup:monitor` last found unhealthy.

## Who may see them

A backup holds the whole database, so the page shows every backup whatever the tenant. Answer for the staff who run the application, never for a tenant's administrators.

In Rust and Go the user's model answers. The panel lists the plugin's checks among its abilities, by the same names in both, so a role that a permissions editor stores holds in either. A grant hook, `authorize_with` in Rust and `AuthorizeFunc` in Go, answers them before the user's methods do:

| Ability | What it decides | Who, unless a hook answers |
|---|---|---|
| `BackupPolicy::view_any` | Opening the page | Who sees the backups |
| `BackupPolicy::view` | An archive in the list | Who sees the backups |
| `BackupPolicy::create` | A form for an archive, which only a run makes | Nobody |
| `BackupPolicy::update` | Editing an archive | Nobody |
| `BackupPolicy::delete` | Deleting an archive | Who makes the backups, but for the newest archive of its destination |
| `DownloadArchive::authorize` | A download | Who downloads the backups |
| `BackUpNow::authorize` | **Back up now** | Who makes the backups |

In PHP the application's gate answers `viewBackups`, `manageBackups` and `downloadBackups`. The last two need the first as well.

The newest archive of a destination stays even for a role that may delete: the delete reads the disks again and refuses it.

In a panel with an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), the log keeps who started a backup, who downloaded which archive and who deleted one. The entries of a deleted archive show to whoever may list the backups.

## Where the languages differ

| | Rust and Go | PHP |
|---|---|---|
| Who sees, makes, deletes and downloads | The user's model, or the panel's grant hook | The gate |
| laravel-backup's settings | The plugin takes them and installs the package | `config/backup.php`, as Spatie documents it |
| **Back up now** | Six hours | Six hours, or what `timeout()` says, which the queue connection's `retry_after` has to exceed |

## What it leaves out

- **A partial backup.** Spatie's monitoring can't tell one from a whole backup, so a card would be green with no whole backup behind it. Give one a backup name and a monitor of its own.
- **A restore**, which neither package has, and a clean-up button: retention stays `backup:clean`'s, on the schedule.

## Releases

A tag `vX.Y.Z` releases the crate at that version, tags the Go module `go/vX.Y.Z` and is the PHP package's version on Packagist, once `CHANGELOG.md` has a section of it, the crate's manifest is at it, the crate and the module build and `composer.json` requires a release of Halogen.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose), and [Packagist's](https://packagist.org/apidoc#list-security-advisories) for a PHP package, which takes the advisory that the repository publishes on GitHub.

## License

Licensed under the [MIT license](LICENSE).
