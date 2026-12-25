// Package migrations holds the workflow tables of
// docs/production/queues-and-files.md.
package migrations

//#region test-and-deploy/workers/3
import (
	"go.laravel.com/db"
	"go.laravel.com/workflow"
)

// All are the application's migrations, in order.
var All = []db.Migration{
	{Name: "2026_12_10_019001_create_workflow_tables", Run: workflow.CreateTables}, // [!code ++]
}

//#endregion test-and-deploy/workers/3
