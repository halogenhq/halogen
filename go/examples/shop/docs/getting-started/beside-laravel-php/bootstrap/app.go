// Package bootstrap holds the samples for
// docs/getting-started/beside-laravel-php.md.
package bootstrap

import (
	laravel "go.laravel.com"
	"go.laravel.com/config"
)

// Options keeps the panel's batches apart from the PHP application's.
func Options() laravel.Options {
	return laravel.Options{
		//#region getting-started/beside-laravel-php/batches
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.Queue.Batches.Table = "panel_job_batches"
			cfg.Queue.Batches.JobsTable = "panel_job_batch_jobs"
		},
		//#endregion getting-started/beside-laravel-php/batches
	}
}
