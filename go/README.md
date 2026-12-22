# halogen-backup

The application's backups on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-backup for Go](https://spatie.be/docs/laravel-backup-go). Each monitored destination has a card that says what is wrong with it, and one list has the archives of all of them. **Back up now** makes a backup on the queue, and the page follows it to its end. The [repository's README](../README.md) says what the page does, who may see it and where Rust and Go differ.

## Installation

Add the module to your application:

```shell
go get github.com/halogenhq/halogen-backup/go@main
```

Install your database's dump tool too, such as `pg_dump`, on the machine that runs the queue.

Say who sees the backups, who makes them and deletes an archive, and who downloads one:

```go
func (u User) CanViewBackups() bool     { return u.IsAdmin() }
func (u User) CanManageBackups() bool   { return u.IsAdmin() }
func (u User) CanDownloadBackups() bool { return u.IsOwner() }
```

Then add the plugin to the panel, in `admin/panel.go`. The page shows the monitored destinations, so monitor each disk that you back up to:

```go
import (
	backup "github.com/halogenhq/halogen-backup/go"
	spatie "github.com/spatie/laravel-backup-go"
)

halogen.NewPanel("admin", viewPanel).
	DatabaseNotifications(databasenotifications.New("notifications")).
	Plugins(backup.New[models.User](func(cfg *spatie.Config) {
		cfg.Name = "shop"
		cfg.Disks = []string{"backups"}
		cfg.Monitors = []spatie.Monitor{{
			Name:   "shop",
			Disks:  []string{"backups"},
			Checks: []spatie.HealthCheck{spatie.MaximumAge(24 * time.Hour)},
		}}
		cfg.Notifications.MailTo = "ops@example.com"
	}).NavigationGroup("Administration"))
```

**Back up now** runs on the queue and tells who pressed it how it went in a database notification, so the panel keeps [database notifications](https://halogenhq.dev/go/docs/0.x/panels/notifications#database). The panel installs laravel-backup with its commands, so your application doesn't list the package. Its [documentation](https://spatie.be/docs/laravel-backup-go) has the other settings. Set `BACKUP_ARCHIVE_PASSWORD` to encrypt the archives.

## Settings

| Setter | What it does |
|---|---|
| `NavigationGroup("Administration")` | Files the page in your sidebar group |
| `Cluster(cluster)` | Files it in your cluster instead |

The page downloads and deletes an archive through Laravel's disk of the destination's name, so keep your backups on disks of the application's configuration rather than ones that `cfg.ResolveDisk` makes, until [spatie/laravel-backup-go#3](https://github.com/spatie/laravel-backup-go/issues/3).

**Back up now** runs on the `backups` queue, where a long backup holds up no other job, so run a worker for it beside your others: `laravel queue:work --queue=backups`. The panel and the workers have to share the default cache store, such as `database` or `redis`, which keeps the reading of the disks and the locks.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and your translation in your application's [language files](https://laravel.com/go/docs/0.x/localization), which come before the plugin's:

```json
{
    "Back up now": "Hacer una copia ahora"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. One without a translation shows in English.

## Schedule the backups

```go
func Schedule(ctx context.Context, s *schedule.Schedule) {
	s.Command("backup:clean --isolated").DailyAt("01:00")
	s.Command("backup:run --isolated").DailyAt("01:30")
	s.Command("backup:monitor").DailyAt("09:00")
}
```

With `--isolated` a scheduled backup and **Back up now** never run at once. `backup:clean` deletes the old archives, so schedule it wherever people press the button.

## Compatibility

The module has no release yet, since it requires a commit of Halogen, which has no Go release yet. Both follow once Halogen tags it.

## Development

The tests run on SQLite in memory, or on the database that `DATABASE_URL` names:

```shell
cd go
go vet ./...
go test ./...
DATABASE_URL=postgres://127.0.0.1/backup go test ./...
```

## License

Licensed under the [MIT license](../LICENSE).
