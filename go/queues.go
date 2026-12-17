package operations

import (
	"context"
	"fmt"
	"log/slog"
	"maps"
	"slices"
	"strings"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/date"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

func queuesPage[U User](queues []Queue) *halogen.Page[struct{}, U] {
	return halogen.NewPage[struct{}]("Queues", View[U]).
		AccessAbility("OperationsPolicy::view_any").
		Slug("queues").
		NavigationIcon(schema.IconLayers).
		NavigationSort(1).
		HeaderWidgets(widgets.New(QueueSizes[U]{queues: queues}).Poll(10 * time.Second))
}

// Queue is one of a connection's queues.
type Queue struct{ Connection, Name string }

// QueueSizes shows a card for each connection's own queue and for each that
// the plugin's Queues names.
type QueueSizes[U User] struct{ queues []Queue }

// Content returns the cards.
func (w QueueSizes[U]) Content(ctx context.Context, _ *widgets.Context[U, struct{}]) (*widgets.StatsOverview, error) {
	var cards []*widgets.Stat
	for _, watched := range watchedQueues(config.From(ctx).Queue.Connections, w.queues) {
		label := watched.Name + " on " + watched.Connection
		sizes, counted, err := queue.From(ctx).Sizes(ctx, watched.Connection, watched.Name)
		switch {
		case err != nil:
			// One connection that doesn't answer leaves the others' cards.
			slog.ErrorContext(ctx, "operations: a queue can't be read", "connection", watched.Connection, "queue", watched.Name, "error", err)
			cards = append(cards, widgets.NewStat(label, "No answer").
				Description("The connection can't be read. The log has the error.").
				Icon(schema.IconCircleX).
				Color(schema.ColorDanger))
		case !counted:
			cards = append(cards, widgets.NewStat(label, "Not counted").Description("The connection's driver counts no jobs."))
		default:
			cards = append(cards, queueCard(label, sizes, date.Now(ctx)))
		}
	}

	return widgets.NewStatsOverview(cards...).EmptyState(
		widgets.NewEmptyState("No queue keeps its jobs").
			Description("Each connection runs a job as it's dispatched, or discards it.").
			Icon(schema.IconLayers),
	), nil
}

// Each connection that keeps jobs with its own queue, then the named queues
// that aren't one of those.
func watchedQueues(connections map[string]config.QueueConnection, named []Queue) []Queue {
	var watched []Queue
	for _, name := range slices.Sorted(maps.Keys(connections)) {
		if connection := connections[name]; connection.Driver != "sync" && connection.Driver != "discard" {
			watched = append(watched, Queue{Connection: name, Name: connection.Queue})
		}
	}
	for _, queue := range named {
		if !slices.Contains(watched, queue) {
			watched = append(watched, queue)
		}
	}

	return watched
}

func queueCard(label string, sizes queue.Sizes, now time.Time) *widgets.Stat {
	parts := []string{fmt.Sprintf("%d delayed", sizes.Delayed), fmt.Sprintf("%d running", sizes.Reserved)}
	if !sizes.OldestPending.IsZero() {
		parts = append(parts, "oldest waits "+age(now.Sub(sizes.OldestPending)))
	}

	return widgets.NewStat(label, sizes.Pending).
		Description(strings.Join(parts, ", ")).
		Icon(schema.IconLayers)
}

func age(waited time.Duration) string {
	switch {
	case waited < time.Minute:
		return fmt.Sprintf("%d s", int(max(waited, 0).Seconds()))
	case waited < time.Hour:
		return fmt.Sprintf("%d min", int(waited.Minutes()))
	case waited < 24*time.Hour:
		return fmt.Sprintf("%d h", int(waited.Hours()))
	default:
		return fmt.Sprintf("%d d", int(waited.Hours()/24))
	}
}
