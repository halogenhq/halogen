package widgets

import (
	"context"
	"errors"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// VenueActivity is below a venue's View page: how many of its meetups have
// taken place, how long ago the last one was and how many of their seats they
// reserved, or, before the first, a link to plan one for the staff who may.
type VenueActivity struct {
	Meetups *halogen.Resource[models.Meetup, models.User]
}

// Content counts the meetups already held, whose reserved seats are final.
func (w VenueActivity) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	venue, err := strconv.ParseInt(c.RecordKey(), 10, 64)
	if err != nil {
		return widgets.NewStatsOverview(), nil
	}
	held := func() *model.Builder[models.Meetup] {
		return model.Query[models.Meetup]().WhereEq("venue_id", venue).WhereLt("starts_at", date.Now(ctx).UTC())
	}
	last, err := held().OrderByDesc("starts_at").First(ctx)
	if _, none := errors.AsType[*db.NotFoundError](err); none {
		empty := widgets.NewEmptyState(newsroom.Words.Label("widgets.no_meetups_held")).
			Description(newsroom.Words.Label("widgets.no_meetups_held_description")).
			Icon(schema.IconCalendarDays)
		if auth.Authorize(ctx, policies.CreateMeetup()) == nil {
			url, err := w.Meetups.CreateURL(ctx)
			if err != nil {
				return nil, err
			}
			empty.Action(newsroom.Words.Label("widgets.plan_meetup"), url)
		}
		return widgets.NewStatsOverview().EmptyState(empty), nil
	}
	if err != nil {
		return nil, err
	}
	meetups, err := widgets.NewStatAggregate(held()).Label(newsroom.Words.Label("widgets.meetups_held")).Count(ctx)
	if err != nil {
		return nil, err
	}
	seats, err := widgets.NewStatAggregate(held()).Label(newsroom.Words.Label("widgets.seats_reserved")).Sum(ctx, func(m *models.Meetup) *int32 { return &m.ReservedSeats })
	if err != nil {
		return nil, err
	}

	// A meetup without a limit reserves no seat.
	capacity, err := held().Sum[int64](ctx, "capacity")
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(meetups.Description(newsroom.Words.Label("widgets.last_meetup")).DescriptionValue("last", widgets.Since(last.StartsAt)), seats.Target(capacity)), nil
}

// AgendaOverview is a meetup's programme at a glance, above its Agenda
// page: its slots, how many of them their speakers agreed to, and when the
// last one ends, which the venue's booking has to cover.
type AgendaOverview struct{}

// Content reads the slots of the page's meetup, which the Agenda page's
// scope keeps to.
func (AgendaOverview) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	slots, err := c.Scope(model.Query[models.AgendaItem]()).Get(ctx)
	if err != nil {
		return nil, err
	}
	confirmed := 0
	var ends time.Duration
	for _, slot := range slots {
		if slot.Confirmed {
			confirmed++
		}
		starts, err := time.Parse(time.TimeOnly, slot.StartsAt)
		if err != nil {
			return nil, err
		}
		end := time.Duration(starts.Hour())*time.Hour + time.Duration(starts.Minute())*time.Minute
		if slot.Minutes != nil {
			end += time.Duration(*slot.Minutes) * time.Minute
		}
		// A slot past midnight ends on the clock's next turn.
		ends = max(ends, end%(24*time.Hour))
	}
	agreed := schema.ColorWarning
	if confirmed == len(slots) {
		agreed = schema.ColorSuccess
	}
	stats := []*widgets.Stat{
		widgets.NewStat(newsroom.Words.Message(ctx, "widgets.slots"), len(slots)).Icon(schema.IconListOrdered),
		widgets.NewStat(newsroom.Words.Message(ctx, "widgets.confirmed"), confirmed).Icon(schema.IconCircleCheck).Color(agreed),
	}
	if len(slots) > 0 {
		stats = append(stats, widgets.NewStat(newsroom.Words.Message(ctx, "widgets.ends_at"), fmt.Sprintf("%02d:%02d", int(ends.Hours()), int(ends.Minutes())%60)).Icon(schema.IconClock))
	}

	return widgets.NewStatsOverview(stats...), nil
}
