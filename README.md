# halogen-backup

The application's backups on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-backup](https://spatie.be/docs/laravel-backup-rust) for Laravel for Rust and [its Go port](https://spatie.be/docs/laravel-backup-go). Each monitored destination has a card that says what is wrong with it, and one list has the archives of all of them, newest first. **Back up now** makes a whole backup on the `backups` queue, and the page follows it to its end. A scheduled run that failed at night shows there in the morning, and the application's log says why.

| Edition | Package |
|---|---|
| [Laravel for Rust](rust/README.md) | `halogen-backup` |
| [Laravel for Go](go/README.md) | `github.com/halogenhq/halogen-backup/go` |

Neither package has a release yet. An edition's README has its installation from this repository, its settings and its tests.

The plugin draws with Halogen's own list and widgets, so it has no frontend of its own and runs on every renderer. Every word that it shows is a key of its catalog, `lang/en.json` and `lang/vi.json`, the same in both editions.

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

The panel lists the plugin's checks among its abilities, by the same names in both editions, so a role that a permissions editor stores holds in either. A grant hook, `authorize_with` in Rust and `AuthorizeFunc` in Go, answers them before the user's methods do:

| Ability | What it decides | Who, unless a hook answers |
|---|---|---|
| `BackupPolicy::view_any` | Opening the page | Who sees the backups |
| `BackupPolicy::view` | An archive in the list | Who sees the backups |
| `BackupPolicy::create` | A form for an archive, which only a run makes | Nobody |
| `BackupPolicy::update` | Editing an archive | Nobody |
| `BackupPolicy::delete` | Deleting an archive | Who makes the backups, but for the newest archive of its destination |
| `DownloadArchive::authorize` | A download | Who downloads the backups |
| `BackUpNow::authorize` | **Back up now** | Who makes the backups |

The newest archive of a destination stays even for a role granted `BackupPolicy::delete`: the delete reads the disks again and refuses it.

In a panel with an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), the log keeps who started a backup, who downloaded which archive and who deleted one. The entries of a deleted archive show to whoever may list the backups.

## Where the editions differ

laravel-backup's Go port keeps two things to itself that the crate gives, so the Go edition does them on Laravel's side. A Rust application can't translate the plugin yet:

| | Rust | Go |
|---|---|---|
| The disk of a download and a delete | The one that laravel-backup reads | Laravel's disk of the name, so a disk that a custom `ResolveDisk` makes is listed but not reached ([spatie/laravel-backup-go#3](https://github.com/spatie/laravel-backup-go/issues/3)) |
| Back up now's lock | laravel-backup's own, through its `isolated` option | The lock that the port's `backup:run --isolated` takes, by its name, since the port's `Run` takes none ([spatie/laravel-backup-go#2](https://github.com/spatie/laravel-backup-go/issues/2)) |
| Another language than English and Vietnamese | Waits on [laravel/rust-framework#1293](https://github.com/laravel/rust-framework/issues/1293) | The application gives the plugin's catalog each locale's messages, as the [Go README](go/README.md#languages) shows |

## What it leaves out

- **A partial backup.** Spatie's monitoring can't tell one from a whole backup, so a card would be green with no whole backup behind it. Give one a backup name and a monitor of its own.
- **A restore**, which neither package has, and a clean-up button: retention stays `backup:clean`'s, on the schedule.

## Releases

A tag `vX.Y.Z` releases the crate and the Go module at that version, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the edition's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
