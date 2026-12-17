# halogen-health

The application's health checks on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-health for Go](https://spatie.be/docs/laravel-health-go). Each check has a card with its last result, a table keeps the runs before it, and **Run checks** runs them again. The sidebar counts the checks that need attention, and so does a card on the home dashboard.

## Installation

Add the module to your application:

```shell
go get github.com/halogenhq/halogen-health/go@main
```

Say who sees the results, which name your services and may quote their errors, and who runs the checks:

```go
func (u User) CanViewHealth() bool      { return u.IsAdmin() }
func (u User) CanRunHealthChecks() bool { return u.IsAdmin() }
```

Then add the plugin to the panel with your checks, in `admin/panel.go`:

```go
import (
	health "github.com/halogenhq/halogen-health/go"
	checks "github.com/spatie/laravel-health-go"
)

halogen.NewPanel("admin", viewPanel).
	Plugins(health.New[models.User](func(config *checks.Config) {
		config.Checks = []checks.Registration{
			checks.Register("Debug mode", checks.DebugModeCheck{}),
			checks.Register("Disk space", checks.UsedDiskSpaceCheck{WarnAbove: 70, FailAbove: 90}),
		}
	}).NavigationGroup("Administration"))
```

The panel installs laravel-health, with its commands and the table of its runs, so your application doesn't list the package. Run `laravel migrate` to create the table.

## Schedule the checks

The page shows what the last run found. Schedule the runs in your application's `Options.Schedule`:

```go
func Schedule(ctx context.Context, s *schedule.Schedule) {
	s.Command("health:check").EveryMinute()
}
```

## Configuration

laravel-health reads its settings from the environment, such as `HEALTH_NOTIFICATIONS_ENABLED`, and its [documentation](https://spatie.be/docs/laravel-health-go) lists them with the checks. A run from the panel sends the same notifications as a scheduled one.

The plugin keeps the runs in the application's database for five days. An application that sets `config.Stores` has an empty table of runs unless its stores include `checks.DatabaseStore("")`, and its cards show what the first store holds.

`Cluster(cluster)` files the page in a cluster instead of a sidebar group. A home dashboard leaves the card out with `WithoutPanelWidgets("health-summary")`.

## Compatibility

The module has no release yet, since it requires a commit of Halogen, whose Go edition has none. Both follow once Halogen tags it.

The `compatibility` workflow runs the [plugin directory](https://github.com/halogenhq/plugins)'s check on the version that `go.mod` requires.

## Development

The tests run on SQLite in memory, or on the database that `DATABASE_URL` names:

```shell
cd go
go vet ./...
go test ./...
DATABASE_URL=postgres://127.0.0.1/health go test ./...
DATABASE_URL=mysql://root@127.0.0.1/health go test ./...
DATABASE_URL=mariadb://root@127.0.0.1/health go test ./...
```

## License

Licensed under the [MIT license](../LICENSE).
