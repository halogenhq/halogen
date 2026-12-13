// Package bootstrap configures Shop: its database, its seed, Halogen's
// console commands, its admin panel, which React draws and halogen:doctor
// checks, the team's notifications, and its schedule.
package bootstrap

//#region reference/routes/1
//#region getting-started/installation/2
import (
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/migrations"
	"shop/database/seeders"
	"shop/models"
)

// Options returns Shop's application: PostgreSQL, MySQL, MariaDB or SQLite,
// as DATABASE_URL says, the admin panel at /admin with the renderer whose
// bundle it serves and the notifications under its bell, Halogen's
// commands for its users, whose halogen:doctor checks the panel, and the
// tasks that its scheduler runs.
func Options() laravel.Options {
	panel := admin.Panel()

	return laravel.Options{
		Routes:     laravel.Routes{Health: "/up"},
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Commands:   console.Commands[models.User](panel),
		Packages:   []laravel.Package{react.New(), admin.Notifications, panel},
		Schedule:   Schedule,
	}
}

//#endregion getting-started/installation/2
//#endregion reference/routes/1
