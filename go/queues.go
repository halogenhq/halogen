package operations

import (
	"context"
	"log/slog"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

func queuesPage[U User](viewAny ability.Ability[U], queues []Queue) *halogen.Page[struct{}, U] {
	return halogen.NewPage[struct{}](Catalog.Label(textQueuesTitle), viewAny).
		Slug("queues").
		NavigationIcon(schema.IconLayers).
		NavigationSort(1).
		HeaderWidgets(widgets.New(QueueSizes[U]{queues: queues}).Poll(10 * time.Second))
}

// Queue is one of a connection's queues.
type Queue struct{ Connection, Name string }

// QueueSizes shows a card for the default connection's own queue and for each
// that the plugin's Queues names.
type QueueSizes[U User] struct{ queues []Queue }

// Content returns the cards.
func (w QueueSizes[U]) Content(ctx context.Context, _ *widgets.Context[U, struct{}]) (*widgets.StatsOverview, error) {
	connections := config.From(ctx).Queue
	var cards []*widgets.Stat
	for _, watched := range watchedQueues(connections, w.queues) {
		label := Catalog.MessageWith(ctx, textQueuesLabel, map[string]string{"queue": watched.Name, "connection": watched.Connection})
		sizes, counted, err := queue.From(ctx).Sizes(ctx, watched.Connection, watched.Name)
		switch {
		case err != nil:
			// One connection that doesn't answer leaves the others' cards.
			if err := reportOnce(ctx, watched, err); err != nil {
				return nil, err
			}
			cards = append(cards, widgets.NewStat(label, Catalog.Message(ctx, textQueuesNoAnswer)).
				Description(Catalog.Label(textQueuesNoAnswerDescription)).
				Icon(schema.IconCircleX).
				Color(schema.ColorDanger))
		case !counted:
			cards = append(cards, widgets.NewStat(label, Catalog.Message(ctx, textQueuesNotCounted)).
				Description(Catalog.Label(textQueuesNotCountedDescription)))
		default:
			cards = append(cards, queueCard(ctx, label, sizes, connections.Connections[watched.Connection].Driver == "sqs"))
		}
	}

	return widgets.NewStatsOverview(cards...).EmptyState(
		widgets.NewEmptyState(Catalog.Label(textQueuesEmptyHeading)).
			Description(Catalog.Label(textQueuesEmptyDescription)).
			Icon(schema.IconLayers),
	), nil
}

// The default connection's own queue when it keeps jobs, then the named
// queues that aren't it.
func watchedQueues(connections config.Queue, named []Queue) []Queue {
	var watched []Queue
	if own, ok := connections.Connections[connections.Default]; ok && own.Driver != "sync" && own.Driver != "discard" {
		watched = append(watched, Queue{Connection: connections.Default, Name: own.Queue})
	}
	for _, queue := range named {
		if !slices.Contains(watched, queue) {
			watched = append(watched, queue)
		}
	}

	return watched
}

// Each tab polls the page, so a connection that stays down is reported once
// an hour, not on every poll.
func reportOnce(ctx context.Context, watched Queue, failure error) error {
	first, err := cache.Add(ctx, "halogen-operations.unread."+watched.Connection+"."+watched.Name, true, time.Hour)
	if first {
		slog.ErrorContext(ctx, "operations: a queue can't be read", "connection", watched.Connection, "queue", watched.Name, "error", failure)
	}

	return err
}

// SQS counts its messages approximately.
func queueCard(ctx context.Context, label string, sizes queue.Sizes, approximate bool) *widgets.Stat {
	counts := map[string]string{"delayed": strconv.FormatInt(sizes.Delayed, 10), "running": strconv.FormatInt(sizes.Reserved, 10)}
	description := Catalog.MessageWith(ctx, textQueuesSizes, counts)
	if approximate {
		description = Catalog.MessageWith(ctx, textQueuesEstimated, counts)
	}

	card := widgets.NewStat(label, sizes.Pending).Icon(schema.IconLayers)
	if sizes.OldestPending.IsZero() {
		return card.Description(description)
	}

	return card.Description(description+" "+Catalog.Message(ctx, textQueuesOldest)).
		DescriptionValue("oldest", widgets.Since(sizes.OldestPending))
}
