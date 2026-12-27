package widgets

import (
	"context"
	"errors"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
)

// NextMeetupData is what the NextMeetup component receives, which
// examples/forge/schemas/next-meetup.schema.json describes: each member is
// null when no meetup is planned.
type NextMeetupData struct {
	Title *string `json:"title"`
	// StartsAt is when it starts, in RFC 3339.
	StartsAt *string `json:"startsAt"`
	// Venue is the venue's name, or none for an online meetup.
	Venue *string `json:"venue"`
	// Location is the venue's place on the map.
	Location *Place `json:"location"`
	// CalendarURL is the meetups' calendar at its month.
	CalendarURL *string `json:"calendarUrl"`
	// Words are the card's words in the reader's language.
	Words NextMeetupWords `json:"words"`
}

// Place is where a venue is on the map, in degrees.
type Place struct {
	Lat float64 `json:"lat"`
	Lng float64 `json:"lng"`
}

// NextMeetupWords are the NextMeetup card's words in the reader's language.
type NextMeetupWords struct {
	None     string `json:"none"`
	InPerson string `json:"inPerson"`
	Online   string `json:"online"`
	When     string `json:"when"`
	Where    string `json:"where"`
	Calendar string `json:"calendar"`
	OpenMap  string `json:"openMap"`
}

func wordsOf(ctx context.Context) NextMeetupWords {
	word := func(text string) string { return lang.Get(ctx, text) }

	return NextMeetupWords{
		None: word("No meetup is planned"), InPerson: word("In person"), Online: word("Online"),
		When: word("When"), Where: word("Where"), Calendar: word("See the month on the calendar"), OpenMap: word("Open the map at :place"),
	}
}

// Component is the name that halogen-extensions.ts registers the card by.
func (NextMeetupData) Component() string { return "NextMeetup" }

// NextMeetup is the next meetup, with its venue's place on the map and a
// link to its month on the meetups' calendar.
type NextMeetup struct {
	// Meetups returns the URL of the meetups' list in the request's panel.
	Meetups func(ctx context.Context) (string, error)
}

// Heading titles the card, also while no meetup is planned.
func (NextMeetup) Heading(ctx context.Context, _ *widgets.Context[models.User, DashboardFilters]) string {
	return lang.Get(ctx, "Next meetup")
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
		return widgets.NewCustom(NextMeetupData{Words: wordsOf(ctx)}), nil
	}
	if err != nil {
		return nil, err
	}
	meetups, err := w.Meetups(ctx)
	if err != nil {
		return nil, err
	}
	month := meetups + "?layout=calendar&date=" + meetup.StartsAt.In(i18n.Timezone(ctx)).Format(time.DateOnly)
	starts := meetup.StartsAt.Format(time.RFC3339)
	data := NextMeetupData{Title: &meetup.Title, StartsAt: &starts, CalendarURL: &month, Words: wordsOf(ctx)}
	if meetup.Venue != nil {
		data.Venue = &meetup.Venue.Name
		if meetup.Venue.Latitude != nil && meetup.Venue.Longitude != nil {
			data.Location = &Place{Lat: *meetup.Venue.Latitude, Lng: *meetup.Venue.Longitude}
		}
	}

	return widgets.NewCustom(data), nil
}
