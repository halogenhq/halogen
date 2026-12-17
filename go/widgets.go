package backup

import (
	"context"
	"fmt"
	"strings"
	"time"

	spatie "github.com/spatie/laravel-backup-go"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

// LastRun shows the last "Back up now", and the last scheduled run when it
// failed as a whole.
type LastRun[U User] struct{}

// Content returns the runs' cards.
func (LastRun[U]) Content(ctx context.Context, _ *widgets.Context[U, struct{}]) (*widgets.StatsOverview, error) {
	run, ran, err := lastRun(ctx)
	if err != nil {
		return nil, err
	}
	failed, err := outcomeOf(ctx, wholeRun)
	if err != nil {
		return nil, err
	}
	var cards []*widgets.Stat
	if ran {
		cards = append(cards, runCard(run))
	}
	// A failure of "Back up now" is told by its event first, just before the job ends.
	told := ran && run.State == RunStateFailed && !failed.FailedAt.After(run.At)
	if failed.Failure != "" && !told {
		cards = append(cards, widgets.NewStat("Last run", "Failed").
			Description(when(failed.FailedAt)+": "+failed.Failure).
			Icon(schema.IconCircleX).
			Color(schema.ColorDanger))
	}

	return widgets.NewStatsOverview(cards...), nil
}

func when(at time.Time) string { return at.UTC().Format("2006-01-02 15:04 UTC") }

func runCard(run Run) *widgets.Stat {
	value, icon, color := "Failed", schema.IconCircleX, schema.ColorDanger
	switch run.State {
	case RunStateQueued:
		value, icon, color = "Waiting for a worker", schema.IconClock, schema.ColorInfo
	case RunStateRunning:
		value, icon, color = "Running", schema.IconLoaderCircle, schema.ColorInfo
	case RunStateFinished:
		value, icon, color = "Finished", schema.IconCircleCheck, schema.ColorSuccess
	case RunStateSkipped:
		value, icon, color = "Skipped: another backup was running", schema.IconCircleMinus, schema.ColorWarning
	}
	description := "By " + run.By + ", " + when(run.At)
	if run.Error != "" {
		description += ": " + run.Error
	}

	return widgets.NewStat("Back up now", value).Description(description).Icon(icon).Color(color)
}

// DestinationCards shows a card for each destination that the application
// monitors, which says what is wrong with it.
type DestinationCards[U User] struct{}

// Content returns the destinations' cards.
func (DestinationCards[U]) Content(ctx context.Context, _ *widgets.Context[U, struct{}]) (*widgets.StatsOverview, error) {
	statuses, err := destinations(ctx)
	if err != nil {
		return nil, err
	}
	var cards []*widgets.Stat
	for _, status := range statuses {
		failed, err := outcomeOf(ctx, destinationID(status.Name, status.Disk))
		if err != nil {
			return nil, err
		}
		cards = append(cards, destinationCard(status, failed))
	}

	return widgets.NewStatsOverview(cards...).EmptyState(
		widgets.NewEmptyState("No destination is monitored").
			Description("Name the backup and its disks in Monitors.").
			Icon(schema.IconDatabaseBackup),
	), nil
}

func destinationCard(status spatie.Status, failed outcome) *widgets.Stat {
	var problems []string
	for _, failure := range status.Failures {
		problems = append(problems, failure.Message)
	}
	if failed.Failure != "" {
		problems = append(problems, "the run of "+when(failed.FailedAt)+" failed: "+failed.Failure)
	}
	value := fmt.Sprintf("%d backups", len(status.Backups))
	switch {
	case !status.Reachable:
		value = "Unreachable"
	case len(status.Backups) == 1:
		value = "1 backup"
	}
	card := widgets.NewStat(status.Name+" on "+status.Disk, value)
	if len(problems) > 0 {
		return card.Description(strings.Join(problems, "; ")).Icon(schema.IconCircleX).Color(schema.ColorDanger)
	}
	if len(status.Backups) > 0 {
		var size int64
		for _, backup := range status.Backups {
			size += backup.Size
		}
		card.Description(fmt.Sprintf("%.1f MB, the last of %s", float64(size)/(1<<20), when(status.Backups[0].Date)))
	}

	return card.Icon(schema.IconCircleCheck).Color(schema.ColorSuccess)
}
