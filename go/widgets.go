package backup

import (
	"context"
	"fmt"
	"strings"
	"time"

	spatie "github.com/spatie/laravel-backup-go"

	"go.laravel.com/lang"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

// LastRun shows the last run, scheduled or started with "Back up now", when
// it failed as a whole, until a run succeeds.
type LastRun[U User] struct{}

// Content returns the card of the failed run.
func (LastRun[U]) Content(ctx context.Context, _ *widgets.Context[U, struct{}]) (*widgets.StatsOverview, error) {
	failed, err := failedAt(ctx, wholeRun)
	if err != nil || failed == nil {
		return widgets.NewStatsOverview(), err
	}

	return widgets.NewStatsOverview(widgets.NewStat(lang.Get(ctx, "Last run"), lang.Get(ctx, "Failed")).
		Description(lang.Get(ctx, "It failed :failed. The log has the error.")).
		DescriptionValue("failed", widgets.Since(*failed)).
		Icon(schema.IconCircleX).
		Color(schema.ColorDanger)), nil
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
		failed, err := failedAt(ctx, destinationID(status.Name, status.Disk))
		if err != nil {
			return nil, err
		}
		cards = append(cards, destinationCard(ctx, status, failed))
	}

	return widgets.NewStatsOverview(cards...).EmptyState(
		widgets.NewEmptyState("No destination is monitored").
			Description("Monitor the backup on each disk that it's made to, in laravel-backup's settings.").
			Icon(schema.IconDatabaseBackup),
	), nil
}

// What is wrong with the destination, then how old its newest archive is and
// how much room the archives take, which the reader's browser writes in their
// locale and time zone. The disk's error, the messages of the application's
// own checks and the run's error are in the log.
func destinationCard(ctx context.Context, status spatie.Status, failed *time.Time) *widgets.Stat {
	var lines []string
	ownChecks := 0
	for _, failure := range status.Failures {
		switch {
		case failure.Check == "IsReachable":
			lines = append(lines, lang.Get(ctx, "The disk can't be read."))
		case failure.Check == maximumAge && len(status.Backups) == 0:
			lines = append(lines, lang.Get(ctx, "The destination has no archive."))
		case failure.Check == maximumAge:
			lines = append(lines, lang.Get(ctx, "The newest archive is older than the monitor allows."))
		case failure.Check == maximumStorage:
			lines = append(lines, lang.Get(ctx, "The archives take more room than the monitor allows."))
		default:
			ownChecks++
		}
	}
	if ownChecks > 0 {
		lines = append(lines, lang.Choice(ctx, ownChecks, "The destination fails one of the application's own checks.", "The destination fails :count of the application's own checks."))
	}
	values := map[string]widgets.Formatted{}
	if failed != nil {
		lines = append(lines, lang.Get(ctx, "The last run failed :failed."))
		values["failed"] = widgets.Since(*failed)
	}
	if !status.Reachable || ownChecks > 0 || failed != nil {
		lines = append(lines, lang.Get(ctx, "The log has the details."))
	}
	healthy := status.Healthy() && failed == nil
	if len(status.Backups) > 0 {
		var size int64
		for _, backup := range status.Backups {
			size += backup.Size
		}
		lines = append(lines, lang.Get(ctx, "The newest archive was made :newest, and the archives take :size."))
		values["newest"], values["size"] = widgets.Since(status.Backups[0].Date), widgets.Bytes(size)
	}
	label := lang.Get(ctx, ":backup on :disk", "backup", status.Name, "disk", status.Disk)
	var card *widgets.Stat
	switch {
	case !status.Reachable:
		card = widgets.NewStat(label, lang.Get(ctx, "Unreachable")).Icon(schema.IconCircleX).Color(schema.ColorDanger)
	case !healthy:
		card = widgets.NewStat(label, lang.Get(ctx, "Unhealthy")).Icon(schema.IconCircleX).Color(schema.ColorDanger)
	default:
		card = widgets.NewStat(label, lang.Get(ctx, "Healthy")).Icon(schema.IconCircleCheck).Color(schema.ColorSuccess)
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
