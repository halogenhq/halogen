package widgets

import (
	"context"
	"errors"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
	"demo/models"
)

// NextMeetupData is what the NextMeetup component receives, which
// resources/js/halogen/next-meetup.schema.json describes: each member is
// null when no meetup is planned.
type NextMeetupData struct {
	Title *string `json:"title"`
	// StartsAt is when it starts, in RFC 3339.
	StartsAt *string `json:"startsAt"`
	// Venue is the venue's name, or none for an online meetup.
	Venue *string `json:"venue"`
	// Location is the venue's place on the map.
	Location *models.Location `json:"location"`
	// CalendarURL is the calendar of the meetup's month.
	CalendarURL *string `json:"calendarUrl"`
}

// Component is the name that halogen-extensions.ts registers the card by.
func (NextMeetupData) Component() string { return "NextMeetup" }

// NextMeetup is the next meetup, with its venue's place on the map and a
// link to the Calendar's month.
type NextMeetup struct {
	// Calendar returns the URL of the Calendar page in the request's panel.
	Calendar func(ctx context.Context) (string, error)
}

// Heading titles the card, also while no meetup is planned.
func (NextMeetup) Heading(ctx context.Context, _ *widgets.Context[models.User, DashboardFilters]) string {
	return newsroom.Words.Message(ctx, "widgets.next_meetup")
}

// Content finds the first meetup that hasn't started, and links its month in
// the user's time zone.
func (w NextMeetup) Content(ctx context.Context, _ *widgets.Context[models.User, DashboardFilters]) (*widgets.Custom[NextMeetupData], error) {
	meetup, err := model.Query[models.Meetup]().
		WhereGe("starts_at", date.Now(ctx).UTC()).
		OrderBy("starts_at").
		With("venue").
		First(ctx)
	if _, none := errors.AsType[*db.NotFoundError](err); none {
		return widgets.NewCustom(NextMeetupData{}), nil
	}
	if err != nil {
		return nil, err
	}
	calendar, err := w.Calendar(ctx)
	if err != nil {
		return nil, err
	}
	month := calendar + "?month=" + meetup.StartsAt.In(i18n.Timezone(ctx)).Format("2006-01")
	starts := meetup.StartsAt.Format(time.RFC3339)
	data := NextMeetupData{Title: &meetup.Title, StartsAt: &starts, CalendarURL: &month}
	if meetup.Venue != nil {
		data.Venue = &meetup.Venue.Name
		if meetup.Venue.Location != nil {
			data.Location = &meetup.Venue.Location.V
		}
	}

	return widgets.NewCustom(data), nil
}
