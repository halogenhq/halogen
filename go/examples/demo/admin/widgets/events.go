package widgets

import (
	"context"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/policies"
)

// VenueActivity is below a venue's View page: how many of its meetups have
// taken place and the seats they reserved, or, before the first, a link to
// plan one for the staff who may.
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
	hosted, err := held().Exists(ctx)
	if err != nil {
		return nil, err
	}
	if !hosted {
		empty := widgets.NewEmptyState("No meetups held yet").
			Description("The meetups that the venue hosts show here once they have taken place.").
			Icon(schema.IconCalendarDays)
		if auth.Authorize(ctx, policies.CreateMeetup()) == nil {
			url, err := w.Meetups.CreateURL(ctx)
			if err != nil {
				return nil, err
			}
			empty.Action("Plan a meetup", url)
		}
		return widgets.NewStatsOverview().EmptyState(empty), nil
	}
	meetups, err := widgets.NewStatAggregate(held()).Label("Meetups held").Count(ctx)
	if err != nil {
		return nil, err
	}
	seats, err := widgets.NewStatAggregate(held()).Label("Seats reserved").Sum(ctx, func(m *models.Meetup) *int32 { return &m.ReservedSeats })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(meetups, seats), nil
}
