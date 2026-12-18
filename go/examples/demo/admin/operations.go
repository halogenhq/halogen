package admin

import (
	operations "github.com/halogenhq/halogen-operations/go"
	monitor "github.com/spatie/laravel-schedule-monitor-go"

	"demo/models"
)

// The queue that sends the issues and the exports, the jobs that failed for
// good and the schedule's tasks, in the Operations cluster. The Forge's own
// migration creates the monitor's tables, since MySQL and MariaDB refuse the
// name of a foreign key of its own migrations
// (spatie/laravel-schedule-monitor-go#2).
func queuedWork() *operations.Plugin[models.User] {
	return operations.New[models.User]().Cluster(Operations).ScheduleMonitor(func(cfg *monitor.Config) {
		cfg.Migrations = false
	})
}
