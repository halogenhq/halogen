// Package bootstrap configures The Forge: its database, its seed and its
// admin panel, which React draws.
package bootstrap

import (
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen/react"

	"demo/admin"
	"demo/database/migrations"
	"demo/database/seeders"
	"demo/resources"
	"demo/services"
)

// Options returns The Forge's application: SQLite or PostgreSQL, as
// DATABASE_URL says, and the admin panel at /admin with the renderer whose
// bundle it serves.
func Options() laravel.Options {
	return laravel.Options{
		Routes:     laravel.Routes{Health: "/up"},
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Views:      resources.Views,
		Services:   laravel.BuildServices(services.New),
		Packages:   []laravel.Package{react.New(), admin.Notifications, admin.Panel()},
	}
}
