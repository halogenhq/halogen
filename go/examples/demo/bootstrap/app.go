// Package bootstrap configures The Forge: its database, its seed and its
// admin panel, which React draws.
package bootstrap

import (
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen/react"

	"demo/admin"
	"demo/database/migrations"
	"demo/database/seeders"
	"demo/models"
	"demo/resources"
	"demo/routes"
	"demo/services"
)

// Options returns The Forge's application: SQLite or PostgreSQL, as
// DATABASE_URL says, the admin panel at /admin with the renderer whose
// bundle it serves, and the page that its verification links open.
func Options() laravel.Options {
	return laravel.Options{
		Routes: laravel.Routes{Web: routes.Web, Health: "/up"},
		Middleware: func(m *laravel.Middleware, _ *config.Config) {
			m.Web.Append(auth.Session[models.User]{})
		},
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Views:      resources.Views,
		Services:   laravel.BuildServices(services.New),
		Packages:   []laravel.Package{react.New(), admin.Notifications, admin.Panel()},
	}
}
