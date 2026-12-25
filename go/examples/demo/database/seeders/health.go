package seeders

import (
	"context"
	"fmt"

	checks "github.com/spatie/laravel-health-go"
	"go.laravel.com/model"
)

// The health checks' last three mornings before the run's date. The disk ran
// low on the second, until someone cleared the old workbooks.
func health(ctx context.Context) error {
	store := checks.DatabaseStore("")
	for _, morning := range []struct{ days, disk int }{{-3, 64}, {-2, 83}, {-1, 41}} {
		finished := at(ctx, morning.days, 5, 0)
		used := fmt.Sprintf("%d%%", morning.disk)
		disk := checks.Result{Name: "UsedDiskSpace", Label: "UsedDiskSpace", Status: checks.OK, ShortSummary: used}
		if morning.disk > 70 {
			disk.Status = checks.Warning
			disk.NotificationMessage = fmt.Sprintf("The disk is almost full (%s used).", used)
		}
		item, err := store.Encode(checks.Snapshot{
			FinishedAt: finished.Unix(),
			CheckResults: []checks.Result{
				{Name: "Database", Label: "Database", Status: checks.OK},
				{Name: "Cache", Label: "Cache", Status: checks.OK},
				disk,
			},
		})
		if err != nil {
			return err
		}
		item.CreatedAt, item.UpdatedAt = finished, finished
		if err := model.Create(ctx, &item); err != nil {
			return err
		}
	}

	return nil
}
