// Package bootstrap holds the samples for
// docs/getting-started/beside-laravel-php.md.
package bootstrap

//#region getting-started/beside-laravel-php/batches
import (
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/postgres"

	"halogenhq.dev/halogen/console"

	"shop/admin"
	"shop/database/migrations"
	"shop/models"
)

// Options keeps the panel's job batches apart from the PHP application's.
func Options() laravel.Options {
	return laravel.Options{
		Drivers:    []db.Driver{postgres.Driver},
		Migrations: migrations.All,
		Packages:   []laravel.Package{console.New[models.User](), admin.Panel()},
		Configure: func(cfg *config.Config, _ *config.Env) { // [!code ++]
			cfg.Queue.Batches.Table = "panel_job_batches"        // [!code ++]
			cfg.Queue.Batches.JobsTable = "panel_job_batch_jobs" // [!code ++]
		}, // [!code ++]
	}
}

//#endregion getting-started/beside-laravel-php/batches
