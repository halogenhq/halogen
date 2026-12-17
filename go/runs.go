package backup

import (
	"context"
	"log/slog"
	"time"

	spatie "github.com/spatie/laravel-backup-go"
	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/queue"
)

const runKey = "halogen-backup.run"

// RunState is how far the last "Back up now" has come.
type RunState string

// The states of a run. A queued one waits for a worker, and a skipped one found
// another backup command running and made none.
const (
	RunStateQueued   RunState = "queued"
	RunStateRunning  RunState = "running"
	RunStateFinished RunState = "finished"
	RunStateSkipped  RunState = "skipped"
	RunStateFailed   RunState = "failed"
)

// Run is the last "Back up now", as the application's cache keeps it.
type Run struct {
	// By is who started it.
	By    string   `json:"by"`
	State RunState `json:"state"`
	// Error is why it failed.
	Error string `json:"error"`
	// At is when it came to this state.
	At time.Time `json:"at"`
}

// IsOn reports whether the run still waits or works.
func (r Run) IsOn() bool { return r.State == RunStateQueued || r.State == RunStateRunning }

func lastRun(ctx context.Context) (Run, bool, error) { return cache.Get[Run](ctx, runKey) }

func keepRun(ctx context.Context, by string, state RunState, failure string) error {
	run := Run{By: by, State: state, Error: failure, At: date.Now(ctx)}
	lifetime := kept
	if run.IsOn() {
		// A worker that dies leaves its run on, for as long as the job's unique lock refuses another.
		lifetime = 24 * time.Hour
	}

	return cache.Put(ctx, runKey, run, lifetime)
}

// MakeBackup makes a backup as backup:run --isolated does, for the user named
// By.
type MakeBackup struct{ By string }

// JobName returns the job's name on the queue.
func (MakeBackup) JobName() string { return "halogen-backup.make-backup" }

// JobOptions gives the job the time that a backup takes, and the queue one of
// it at a time.
func (MakeBackup) JobOptions() queue.Options {
	return queue.Options{Timeout: 6 * time.Hour, UniqueFor: 24 * time.Hour}
}

// Handle makes the backup, unless another backup command holds the lock.
func (j MakeBackup) Handle(ctx context.Context) error {
	if err := keepRun(ctx, j.By, RunStateRunning, ""); err != nil {
		return err
	}
	// The lock that backup:run --isolated takes and Run doesn't, until spatie/laravel-backup-go#2.
	ran, err := cache.Lock("spatie.backup", 24*time.Hour).Run(ctx, func(ctx context.Context) error {
		_, err := spatie.From(ctx).Run(ctx, spatie.RunOptions{})

		return err
	})
	if err != nil {
		return err
	}
	state := RunStateFinished
	if !ran {
		state = RunStateSkipped
	}
	if err := keepRun(ctx, j.By, state, ""); err != nil {
		return err
	}

	return forget(ctx)
}

// Failed keeps why the run failed for the page.
func (j MakeBackup) Failed(ctx context.Context, failure error) error {
	if err := keepRun(ctx, j.By, RunStateFailed, failure.Error()); err != nil {
		return err
	}

	return forget(ctx)
}

// What the last runs did on one destination, scheduled ones too. The failure
// stays until a run succeeds.
type outcome struct {
	FailedAt time.Time `json:"failed_at"`
	Failure  string    `json:"failure"`
}

// A failure that names no disk is the whole run's.
const wholeRun = "*"

func outcomeKey(destination string) string { return "halogen-backup.outcome." + destination }

func outcomeOf(ctx context.Context, destination string) (outcome, error) {
	found, _, err := cache.Get[outcome](ctx, outcomeKey(destination))

	return found, err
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
			if err := cache.Forget(ctx, outcomeKey(destinationID(e.BackupName, e.DiskName))); err != nil {
				return err
			}
			if err := cache.Forget(ctx, outcomeKey(wholeRun)); err != nil {
				return err
			}

			return forget(ctx)
		}),
		listen(func(ctx context.Context, e spatie.BackupHasFailed) error {
			destination := wholeRun
			if e.DiskName != "" {
				destination = destinationID(e.BackupName, e.DiskName)
			}

			return cache.Put(ctx, outcomeKey(destination), outcome{FailedAt: date.Now(ctx), Failure: e.Err.Error()}, kept)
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
