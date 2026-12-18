package migrations

import (
	"context"

	monitor "github.com/spatie/laravel-schedule-monitor-go/migrations"
	"go.laravel.com/schema"
)

// The schedule monitor's tables, as its own migrations create them but for
// the name of the log items' foreign key, which MySQL and MariaDB refuse as
// longer than 64 characters (spatie/laravel-schedule-monitor-go#2).
func createScheduleMonitorTables(ctx context.Context) error {
	if err := monitor.All[0].Run(ctx); err != nil {
		return err
	}

	return schema.Create(ctx, "monitored_scheduled_task_log_items", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("monitored_scheduled_task_id").Constrained().Name("monitored_scheduled_task_log_items_task_foreign").CascadeOnDelete()
		table.String("type")
		table.JSON("meta")
		table.Boolean("pending").Default(false)
		table.Timestamp("created_at").Index()
	})
}
