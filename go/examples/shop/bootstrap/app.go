// Package bootstrap configures Shop: its database, its seed, Halogen's
// commands, its admin panel, which React draws, and its schedule.
package bootstrap

//#region resources/labels-and-urls/routes-1
//#region getting-started/installation/2
import (
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen/console"

	"shop/admin"
	"shop/database/migrations"
	"shop/database/seeders"
	"shop/models"
)

// Options returns Shop's application: PostgreSQL, MySQL, MariaDB or SQLite,
// as DATABASE_URL says, Halogen's commands for its users, the admin panel at
// /admin, and the tasks that its scheduler runs.
func Options() laravel.Options {
	return laravel.Options{
		Routes:     laravel.Routes{Health: "/up"},
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Packages:   []laravel.Package{console.New[models.User](), admin.Panel()},
		Schedule:   Schedule,
	}
}

//#endregion getting-started/installation/2
//#endregion resources/labels-and-urls/routes-1
