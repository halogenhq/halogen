// Package bootstrap configures Shop: its database, its seed, Halogen's
// console commands, its admin panel, which React draws, and the team's
// notifications.
package bootstrap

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
// as DATABASE_URL says, Halogen's commands for its users, and the admin panel
// at /admin with the renderer whose bundle it serves and the notifications
// under its bell.
func Options() laravel.Options {
	return laravel.Options{
		Routes:     laravel.Routes{Health: "/up"},
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Commands:   console.Commands[models.User](),
		Packages:   []laravel.Package{react.New(), admin.Notifications, admin.Panel()},
	}
}

//#endregion getting-started/installation/2
