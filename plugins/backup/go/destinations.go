package backup

import (
	"context"
	"log/slog"
	"slices"
	"time"

	spatie "github.com/spatie/laravel-backup-go"
	"go.laravel.com/cache"
)

const (
	readingKey   = "halogen-backup.reading"
	unhealthyKey = "halogen-backup.unhealthy"
	kept         = 30 * 24 * time.Hour
)

// The monitored destinations with their archives. A reading asks a disk for
// each archive's size in a request of its own, so it's kept for a minute.
func destinations(ctx context.Context) ([]spatie.Status, error) {
	return cache.Remember(ctx, readingKey, time.Minute, read)
}

// The same from the disks, before something that can't be taken back. The
// log has what each failed check says, which the destination's card leaves
// out.
func read(ctx context.Context) ([]spatie.Status, error) {
	statuses, err := spatie.From(ctx).Statuses(ctx, "")
	if err != nil {
		return nil, err
	}
	unhealthy := []string{}
	for _, status := range statuses {
		for _, failure := range status.Failures {
			slog.WarnContext(ctx, "halogen-backup: a monitored destination fails a check",
				"backup", status.Name, "disk", status.Disk, "check", failure.Check, "message", failure.Message)
		}
		if !status.Healthy() {
			unhealthy = append(unhealthy, destinationID(status.Name, status.Disk))
		}
	}

	return statuses, cache.Put(ctx, unhealthyKey, unhealthy, kept)
}

// Forgets the reading, once the disks have changed.
func forget(ctx context.Context) error {
	return cache.Forget(ctx, readingKey)
}

// How many destinations the last reading, or the last backup:monitor, found
// unhealthy.
func unhealthy(ctx context.Context) (int, error) {
	found, _, err := cache.Get[[]string](ctx, unhealthyKey)

	return len(found), err
}

// Takes what backup:monitor found of one destination.
func found(ctx context.Context, name, disk string, healthy bool) error {
	unhealthy, _, err := cache.Get[[]string](ctx, unhealthyKey)
	if err != nil {
		return err
	}
	destination := destinationID(name, disk)
	unhealthy = slices.DeleteFunc(unhealthy, func(id string) bool { return id == destination })
	if !healthy {
		unhealthy = append(unhealthy, destination)
	}

	return cache.Put(ctx, unhealthyKey, unhealthy, kept)
}

func destinationID(name, disk string) string { return disk + ":" + name }
