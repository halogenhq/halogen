// Package commands holds the schedule of the Go edition's page "Keep database
// notifications" (docs/go/notifications/database.md) that prunes the read
// notifications.
package commands

//#region notifications/database/12
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/schedule"
)

// Schedule runs the shop's tasks, which bootstrap/app.go passes as the
// application's Options.Schedule.
func Schedule(ctx context.Context, s *schedule.Schedule) {
	s.Call("prune-notifications", PruneNotifications).Daily()
}

// PruneNotifications deletes the notifications read more than 90 days ago.
func PruneNotifications(ctx context.Context) error {
	cutoff := date.Now(ctx).AddDate(0, 0, -90)
	_, err := db.Table("notifications").WhereLt("read_at", cutoff).Delete(ctx)

	return err
}

//#endregion notifications/database/12
