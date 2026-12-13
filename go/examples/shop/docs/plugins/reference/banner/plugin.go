// Package maintenancebanner holds the maintenance banner's installation of
// the Go edition's page "Plugin registration and lifecycle"
// (docs/go/plugins/reference.md).
package maintenancebanner

//#region plugins/reference/5
import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
)

// Config is the banner's message, which the deploy sets.
type Config struct {
	Message string
}

// migrations are the banner's tables, which migrate runs with the
// application's own, in the order of their names.
var migrations = []db.Migration{
	{Name: "2026_12_01_090000_create_maintenance_windows_table", Run: createMaintenanceWindowsTable},
}

// Plugin is the maintenance banner of the panels whose users are U.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

func (*Plugin[U]) ID() string { return "maintenance-banner" }

func (*Plugin[U]) Schema() int { return 1 }

// Install reads the message and adds the banner's migrations, once for the
// application, whichever of its panels list the plugin.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Services(&Config{Message: app.Env().String("MAINTENANCE_BANNER_MESSAGE", "")})
	app.Migrations(migrations...)

	return nil
}

func (*Plugin[U]) Register(*halogen.Panel[U]) {}

func createMaintenanceWindowsTable(ctx context.Context) error {
	return schema.Create(ctx, "maintenance_windows", func(table *schema.Blueprint) {
		table.ID()
		table.Timestamp("starts_at")
		table.Timestamp("ends_at")
		table.Timestamps()
	})
}

//#endregion plugins/reference/5
