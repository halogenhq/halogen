// Package bootstrap holds the application's options of the Go edition's page
// "Upgrade to 0.4 from 0.3" (docs/go/upgrade/0-4.md).
package bootstrap

import (
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/db/postgres"

	"halogenhq.dev/halogen/console"

	"shop/admin"
	"shop/database/migrations"
	"shop/models"
)

//#region upgrade/0-4/packages

// Options lists Halogen's commands and the panel as packages.
func Options() laravel.Options {
	return laravel.Options{
		Drivers:    []db.Driver{postgres.Driver},
		Migrations: migrations.All,
		Packages:   []laravel.Package{console.New[models.User](), admin.Panel()},
	}
}

//#endregion upgrade/0-4/packages
