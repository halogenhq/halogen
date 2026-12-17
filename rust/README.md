# halogen-backup

The application's backups on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-backup](https://spatie.be/docs/laravel-backup-rust). Each destination has a card that says what is wrong with it, and one list has the archives of all of them. **Back up now** makes a backup on the queue, and the page follows it to its end. A scheduled run that failed at night shows there in the morning, with its reason.

## Installation

The crate has no release yet, so add it to your application from its repository:

```shell
cargo add halogen-backup --git https://github.com/halogenhq/halogen-backup --features database-postgres
```

Enable the feature of your database's driver, and `s3` for a disk on S3. Install the driver's dump tool too, such as `pg_dump`, on the machine that runs the queue.

Say who sees the backups, who makes and deletes them, and who downloads one:

```rust
impl halogen_backup::BackupUser for User {
    fn can_view_backups(&self) -> bool {
        self.is_admin()
    }

    fn can_manage_backups(&self) -> bool {
        self.is_admin()
    }

    fn can_download_backups(&self) -> bool {
        self.is_owner()
    }
}
```

Then add the plugin to the panel, in `src/admin/mod.rs`:

```rust
use halogen_backup::BackupPlugin;

Panel::new(AdminPolicy::view_panel)
    .plugin_with(BackupPlugin::default().navigation_group("Administration").queue("backups"))
```

The panel brings laravel-backup's service provider, with its commands and its settings, so your application lists no provider of it.

## Configuration

Name the backup, its disks and what it monitors in `with_config`. The page shows the monitored destinations, so monitor each disk that you back up to:

```rust
use halogen_backup::spatie_backup::Config;

.with_config(|config, _| {
    let backup = config.section_mut::<Config>();
    backup.backup.name = "shop".into();
    backup.backup.destination.disks = vec!["backups".into()];
    backup.monitor_backups[0].name = "shop".into();
    backup.monitor_backups[0].disks = vec!["backups".into()];
    backup.notifications.mail.to = vec!["ops@example.com".into()];
})
```

laravel-backup's [documentation](https://spatie.be/docs/laravel-backup-rust) has the other settings. `BackupPlugin::cluster::<C>()` files the page in a cluster instead of a sidebar group.

The panel and the queue's workers have to share the default cache store, such as `database` or `redis`, which keeps the run and its lock. A backup may take six hours, so give it a queue and a worker of its own with `queue`.

## Schedule the backups

```rust
.with_schedule(|schedule, _| {
    schedule.command("backup:clean --isolated").daily_at("01:00");
    schedule.command("backup:run --isolated").daily_at("01:30");
    schedule.command("backup:monitor").daily_at("09:00");
})
```

With `--isolated` a scheduled backup and **Back up now** never run at once. Each user starts five an hour at most. `backup:clean` deletes the old ones, so schedule it wherever people press the button. The sidebar counts the destinations that `backup:monitor` or the page found unhealthy.

## Who may see them

A backup holds the whole database, so the page shows every backup whatever the tenant. Answer for the staff who run the application, never for a tenant's administrators.

A download asks for the user's password and has an ability of its own, since whoever has the file has everyone's data. Set `BACKUP_ARCHIVE_PASSWORD` to encrypt the archives.

## What it leaves out

- **A partial backup.** Spatie's monitoring can't tell one from a whole backup, so a card would be green with no whole backup behind it. Give one a backup name and a monitor of its own.
- **Deleting the last backup of a destination.**
- **A restore**, which Spatie's package doesn't have.

## Compatibility

| halogen | halogen-backup |
|---|---|
| 0.5 | 0.1 |

## Development

The tests run on SQLite, or on the database that `DATABASE_URL` names:

```shell
cd rust
cargo clippy --all-targets --features database-sqlite -- -D warnings
cargo test
DATABASE_URL=postgres://127.0.0.1/backup cargo test
```

crates.io trusts the `release` workflow once it has the crate, so publish the first version by hand with an API token, before its tag. Then name the repository, `release.yml` and the `release` environment as the crate's trusted publisher.

## License

Licensed under the [MIT license](LICENSE).
