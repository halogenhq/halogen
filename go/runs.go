package backup

import (
	"context"
	"log/slog"
	"time"

	spatie "github.com/spatie/laravel-backup-go"
	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/date"
)

// makeBackup makes a backup as backup:run --isolated does, and reports
// whether it made one: none while another backup command holds the lock, such
// as the night's.
func makeBackup(ctx context.Context) (bool, error) {
	// The lock that backup:run --isolated takes and Run doesn't, until spatie/laravel-backup-go#2.
	made, err := cache.Lock("spatie.backup", 24*time.Hour).Run(ctx, func(ctx context.Context) error {
		_, err := spatie.From(ctx).Run(ctx, spatie.RunOptions{})

		return err
	})
	if err != nil {
		return false, err
	}

	return made, forget(ctx)
}

// A failure that names no disk is the whole run's.
const wholeRun = "*"

func failedAtKey(destination string) string { return "halogen-backup.failed_at." + destination }

// failedAt returns when the last run failed on one destination, scheduled ones
// too, until a run succeeds, or nil.
func failedAt(ctx context.Context, destination string) (*time.Time, error) {
	at, found, err := cache.Get[time.Time](ctx, failedAtKey(destination))
	if err != nil || !found {
		return nil, err
	}

	return &at, nil
}

// An error from a listener fails the backup that it listens to, so it's logged.
func listen[E any](handle func(ctx context.Context, event E) error) laravel.Listener {
	return laravel.Listen(func(ctx context.Context, event E) error {
		if err := handle(ctx, event); err != nil {
			slog.WarnContext(ctx, "halogen-backup: the panel doesn't show a backup event", "error", err)
		}

		return nil
	})
}

func listeners() []laravel.Listener {
	return []laravel.Listener{
		listen(func(ctx context.Context, e spatie.BackupWasSuccessful) error {
			if err := cache.Forget(ctx, failedAtKey(destinationID(e.BackupName, e.DiskName))); err != nil {
				return err
			}
			if err := cache.Forget(ctx, failedAtKey(wholeRun)); err != nil {
				return err
			}

			return forget(ctx)
		}),
		listen(func(ctx context.Context, e spatie.BackupHasFailed) error {
			slog.ErrorContext(ctx, "halogen-backup: a backup failed", "backup", e.BackupName, "disk", e.DiskName, "error", e.Err)
			destination := wholeRun
			if e.DiskName != "" {
				destination = destinationID(e.BackupName, e.DiskName)
			}

			return cache.Put(ctx, failedAtKey(destination), date.Now(ctx), kept)
		}),
		listen(func(ctx context.Context, _ spatie.CleanupWasSuccessful) error { return forget(ctx) }),
		listen(func(ctx context.Context, e spatie.HealthyBackupWasFound) error {
			return found(ctx, e.BackupName, e.DiskName, true)
		}),
		listen(func(ctx context.Context, e spatie.UnhealthyBackupWasFound) error {
			return found(ctx, e.BackupName, e.DiskName, false)
		}),
	}
}
