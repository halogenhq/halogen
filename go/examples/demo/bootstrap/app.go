// Package bootstrap configures The Forge: its database, its seed, its admin
// panel and its contributors' portal, which React draws.
package bootstrap

import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/schedule"

	"halogenhq.dev/halogen/console"

	"demo/admin"
	"demo/database/migrations"
	"demo/database/seeders"
	"demo/handlers/login"
	"demo/models"
	"demo/resources"
	"demo/routes"
	"demo/services"
	"demo/write"
)

// Options returns The Forge's application: PostgreSQL, MySQL, MariaDB or
// SQLite, as DATABASE_URL says, Halogen's commands, the admin panel at /admin
// and the contributors' portal at /write, the magazine's login page, and the
// page that verification links open.
func Options() laravel.Options {
	return laravel.Options{
		Routes: laravel.Routes{Web: routes.Web, Health: "/up"},
		Middleware: func(m *laravel.Middleware, _ *config.Config) {
			m.Web.Append(auth.Session[models.User]{})
		},
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Morphs:     []any{models.Post{}, models.Meetup{}},
		Seeders:    seeders.All,
		Views:      resources.Views,
		Services:   laravel.BuildServices(services.New),
		Packages:   []laravel.Package{console.New[models.User](), admin.Panel(), write.Panel()},
		Schedule:   tasks,
		Listeners:  append(admin.Listeners(), laravel.Listen(login.WatchForGuesses)),
		Jobs:       []any{admin.ReindexPost{}, login.WarnOfGuesses{}},
	}
}

// The panels sweep their stale files on a schedule of their own.
func tasks(_ context.Context, s *schedule.Schedule) {
	// What the admins' Health page shows, and who hears of a check that fails.
	s.Command("health:check").EveryMinute()
}
