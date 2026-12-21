// Package bootstrap holds the samples for docs/users-and-access/registration.md.
package bootstrap

import (
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"shop/database/migrations"
	"shop/database/seeders"
	"shop/docs/users-and-access/registration/email-verification/admin"
	"shop/docs/users-and-access/registration/email-verification/routes"
	"shop/models"
)

// Options returns Shop with the panel that verifies addresses and the page
// that its links open.
func Options() laravel.Options {
	return laravel.Options{
		//#region users-and-access/registration/email-verification-3
		Routes: laravel.Routes{Web: routes.Web, Health: "/up"},
		Middleware: func(m *laravel.Middleware, _ *config.Config) {
			m.Web.Append(auth.Session[models.User]{})
		},
		//#endregion users-and-access/registration/email-verification-3
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Packages:   []laravel.Package{admin.Panel()},
	}
}
