// Package bootstrap configures The Forge: its database, its seed, its admin
// panel and its contributors' portal, which React draws.
package bootstrap

import (
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/react"

	"demo/admin"
	"demo/database/migrations"
	"demo/database/seeders"
	"demo/models"
	"demo/resources"
	"demo/routes"
	"demo/services"
	"demo/write"
)

// Options returns The Forge's application: PostgreSQL, MySQL, MariaDB or
// SQLite, as DATABASE_URL says, the admin panel at /admin and the
// contributors' portal at /write with the renderer whose bundle they serve,
// the magazine's login page, the page that verification links open, and
// Halogen's commands, whose halogen:doctor checks the panels.
func Options() laravel.Options {
	panel, portal := admin.Panel(), write.Panel()

	return laravel.Options{
		Routes: laravel.Routes{Web: routes.Web, Health: "/up"},
		Middleware: func(m *laravel.Middleware, _ *config.Config) {
			m.Web.Append(auth.Session[models.User]{})
		},
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Views:      resources.Views,
		Services:   laravel.BuildServices(services.New),
		Packages:   []laravel.Package{react.New(), admin.Notifications, admin.Discussions, panel, portal},
		Listeners:  admin.Listeners(panel),
		Jobs:       []any{admin.ReindexPost{}},
		Commands:   console.Commands[models.User](panel, portal),
	}
}
