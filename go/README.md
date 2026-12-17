# halogen-backup

The application's backups on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-backup for Go](https://spatie.be/docs/laravel-backup-go). Each destination has a card that says what is wrong with it, and one list has the archives of all of them. **Back up now** makes a backup on the queue, and the page follows it to its end. A scheduled run that failed at night shows there in the morning, with its reason.

## Installation

Add the module to your application:

```shell
go get github.com/halogenhq/halogen-backup/go@main
```

Install your database's dump tool too, such as `pg_dump`, on the machine that runs the queue.

Say who sees the backups, who makes and deletes them, and who downloads one:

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
	Plugins(backup.New[models.User](func(cfg *spatie.Config) {
		cfg.Name = "shop"
		cfg.Disks = []string{"backups"}
		cfg.Monitors = []spatie.Monitor{{
			Name:   "shop",
			Disks:  []string{"backups"},
			Checks: []spatie.HealthCheck{spatie.MaximumAge(24 * time.Hour)},
		}}
		cfg.Notifications.MailTo = "ops@example.com"
	}).NavigationGroup("Administration").Queue("backups"))
```

The panel installs laravel-backup with its commands, so your application doesn't list the package. Its [documentation](https://spatie.be/docs/laravel-backup-go) has the other settings. The page deletes and downloads through Laravel's disks, so it doesn't reach one that `cfg.ResolveDisk` makes. `Cluster(cluster)` files the page in a cluster instead of a sidebar group.

The panel and the queue's workers have to share the default cache store, such as `database` or `redis`, which keeps the run and its lock. A backup may take six hours, so give it a queue and a worker of its own with `Queue`.

## Schedule the backups

```go
func Schedule(ctx context.Context, s *schedule.Schedule) {
	s.Command("backup:clean --isolated").DailyAt("01:00")
	s.Command("backup:run --isolated").DailyAt("01:30")
	s.Command("backup:monitor").DailyAt("09:00")
}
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

The module has no release yet, since it requires a commit of Halogen, whose Go edition has none. Both follow once Halogen tags it.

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
