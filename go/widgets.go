package backup

import (
	"context"
	"fmt"
	"strings"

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
		cards = append(cards, runCard(ctx, run))
	}
	// A failure of "Back up now" is told by its event first, just before the job ends.
	told := ran && run.State == RunStateFailed && !failed.FailedAt.After(run.At)
	if failed.Failure != "" && !told {
		cards = append(cards, widgets.NewStat(Catalog.Message(ctx, textScheduledRun), Catalog.Message(ctx, textRunFailed)).
			Description(Catalog.MessageWith(ctx, textScheduledFailure, map[string]string{"error": failed.Failure})).
			DescriptionValue("failed", widgets.Since(failed.FailedAt)).
			Icon(schema.IconCircleX).
			Color(schema.ColorDanger))
	}

	return widgets.NewStatsOverview(cards...), nil
}

func runCard(ctx context.Context, run Run) *widgets.Stat {
	value, icon, color := textRunFailed, schema.IconCircleX, schema.ColorDanger
	switch run.State {
	case RunStateQueued:
		value, icon, color = textRunWaiting, schema.IconClock, schema.ColorInfo
	case RunStateRunning:
		value, icon, color = textRunRunning, schema.IconLoaderCircle, schema.ColorInfo
	case RunStateFinished:
		value, icon, color = textRunFinished, schema.IconCircleCheck, schema.ColorSuccess
	case RunStateSkipped:
		value, icon, color = textRunSkipped, schema.IconCircleMinus, schema.ColorWarning
	}
	description := Catalog.MessageWith(ctx, textRunStartedBy, map[string]string{"name": run.By})
	if run.State == RunStateFailed {
		description = Catalog.MessageWith(ctx, textRunFailedFor, map[string]string{"name": run.By, "error": run.Error})
	}

	return widgets.NewStat(Catalog.Message(ctx, textBackUpNow), Catalog.Message(ctx, value)).
		Description(description).
		DescriptionValue("at", widgets.Since(run.At)).
		Icon(icon).
		Color(color)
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
		cards = append(cards, destinationCard(ctx, status, failed))
	}

	return widgets.NewStatsOverview(cards...).EmptyState(
		widgets.NewEmptyState(Catalog.Label(textNoDestination)).
			Description(Catalog.Label(textNoDestinationDescription)).
			Icon(schema.IconDatabaseBackup),
	), nil
}

// What is wrong with the destination, then how old its newest archive is and
// how much room the archives take, which the reader's browser writes in their
// locale and time zone.
func destinationCard(ctx context.Context, status spatie.Status, last outcome) *widgets.Stat {
	var lines []string
	values := map[string]widgets.Formatted{}
	for _, failure := range status.Failures {
		lines = append(lines, problem(ctx, status, failure))
	}
	if last.Failure != "" {
		lines = append(lines, Catalog.MessageWith(ctx, textRunFailedOnDisk, map[string]string{"error": last.Failure}))
		values["failed"] = widgets.Since(last.FailedAt)
	}
	healthy := status.Healthy() && last.Failure == ""
	if len(status.Backups) > 0 {
		var size int64
		for _, backup := range status.Backups {
			size += backup.Size
		}
		lines = append(lines, Catalog.Message(ctx, textUsage))
		values["newest"], values["size"] = widgets.Since(status.Backups[0].Date), widgets.Bytes(size)
	}
	label := Catalog.MessageWith(ctx, textDestination, map[string]string{"backup": status.Name, "disk": status.Disk})
	var card *widgets.Stat
	switch {
	case !status.Reachable:
		card = widgets.NewStat(label, Catalog.Message(ctx, textUnreachable)).Icon(schema.IconCircleX).Color(schema.ColorDanger)
	case !healthy:
		card = widgets.NewStat(label, Catalog.Message(ctx, textUnhealthy)).Icon(schema.IconCircleX).Color(schema.ColorDanger)
	default:
		card = widgets.NewStat(label, Catalog.Message(ctx, textHealthy)).Icon(schema.IconCircleCheck).Color(schema.ColorSuccess)
	}
	if len(lines) == 0 {
		return card
	}
	card.Description(strings.Join(lines, " "))
	for name, value := range values {
		card.DescriptionValue(name, value)
	}

	return card
}

// The names that the port's monitor gives its own checks.
var (
	maximumAge     = fmt.Sprintf("%T", spatie.MaximumAge(0))
	maximumStorage = fmt.Sprintf("%T", spatie.MaximumStorage(0))
)

// laravel-backup's own checks in the reader's words, and the application's own
// checks in theirs.
func problem(ctx context.Context, status spatie.Status, failure spatie.Failure) string {
	switch {
	case failure.Check == "IsReachable":
		return Catalog.MessageWith(ctx, textCantRead, map[string]string{"error": failure.Message})
	case failure.Check == maximumAge && len(status.Backups) == 0:
		return Catalog.Message(ctx, textNoArchive)
	case failure.Check == maximumAge:
		return Catalog.Message(ctx, textTooOld)
	case failure.Check == maximumStorage:
		return Catalog.Message(ctx, textTooLarge)
	default:
		return failure.Message
	}
}
