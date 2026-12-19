package admin

import (
	"context"
	"fmt"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// CalendarProps is what the Calendar page component receives as props,
// which the Rust edition's resources/js/halogen/calendar.schema.json
// describes.
type CalendarProps struct {
	// Month is the month shown, as 2026-12.
	Month string `json:"month"`
	// PreviousMonth and NextMonth are the months around it, which the page's
	// month parameter takes.
	PreviousMonth string `json:"previousMonth"`
	NextMonth     string `json:"nextMonth"`
	// Weeks is the month's grid: whole weeks from Monday to Sunday, so the
	// first and last start and end in the months around it.
	Weeks [][]CalendarDay `json:"weeks"`
	// MoveURL is where a meetup that the user drops on another day moves,
	// for those who organise meetups.
	MoveURL *string `json:"moveUrl"`
	// Words are the page's words in the user's language.
	Words CalendarWords `json:"words"`
}

// CalendarWords are the Calendar's words in the user's language, where
// :month stands for the month's name, which the browser writes.
type CalendarWords struct {
	Months           string `json:"months"`
	EventsIn         string `json:"eventsIn"`
	Empty            string `json:"empty"`
	EmptyDescription string `json:"emptyDescription"`
	Stays            string `json:"stays"`
	Post             string `json:"post"`
	Meetup           string `json:"meetup"`
}

func calendarWords(ctx context.Context) CalendarWords {
	return CalendarWords{
		Months:           newsroom.Words.Message(ctx, "calendar.months"),
		EventsIn:         newsroom.Words.Message(ctx, "calendar.events_in"),
		Empty:            newsroom.Words.Message(ctx, "calendar.empty"),
		EmptyDescription: newsroom.Words.Message(ctx, "calendar.empty_description"),
		Stays:            newsroom.Words.Message(ctx, "calendar.stays"),
		Post:             newsroom.Words.Message(ctx, "calendar.post"),
		Meetup:           newsroom.Words.Message(ctx, "calendar.meetup"),
	}
}

// CalendarDay is a day of the grid, with what happens on it in the panel's
// time zone, the staff member's own or the newsroom's.
type CalendarDay struct {
	Date string `json:"date"`
	// InMonth reports whether the day is in the month shown. The others have
	// no events.
	InMonth bool            `json:"inMonth"`
	Events  []CalendarEvent `json:"events"`
}

// CalendarEvent is a post published, or a meetup held, on a day of the
// month.
type CalendarEvent struct {
	Kind  string `json:"kind"`
	Title string `json:"title"`
	// At is when it happens, in RFC 3339.
	At string `json:"at"`
	// URL is the record's page that the user may open, or none.
	URL *string `json:"url"`
	// Meetup is the meetup's key, when the user may move it to another day.
	Meetup *int64 `json:"meetup"`
}

// CalendarQuery is the calendar's parameters: the month that it shows, as
// 2026-12, or else the current month.
type CalendarQuery struct {
	Month string `json:"month"`
}

// CalendarPage is the month's published posts and meetups as a month grid,
// which no schema page renders, on a page that the Calendar component of
// the demo's asset module renders inside the panel's layout, at the Events
// desk. Its month parameter pages from month to month, and an organiser
// moves a meetup by dropping it on another day (MoveMeetup). The posts are
// those the user reaches on the posts list, so a writer sees only their
// own, and a post that was unpublished keeps its publication time but is no
// longer out.
//
// The contributors' portal registers a value without the staff's posts and
// meetups resources: its month shows the meetups alone, which writers pitch
// their posts around, with no links, since the posts that are out and the
// meetups' own pages are the staff's, in /admin.
type CalendarPage struct {
	posts   *Resource[models.Post]
	meetups *Resource[models.Meetup]
}

// Calendar returns the Calendar as the panel registers it, over the
// panel's posts and meetups, whose pages its events link to: at the Events
// desk after the meetups and venues, as wide as the window, since a month
// grid reads better the wider it is, with the meetups of the week in its
// badge.
func Calendar(posts *Resource[models.Post], meetups *Resource[models.Meetup]) *halogen.CustomPage[models.User] {
	return halogen.NewCustomPage(CalendarPage{posts: posts, meetups: meetups}).
		NavigationIcon(schema.IconCalendar).
		NavigationGroup(deskEvents).
		NavigationSort(3).
		MaxContentWidth(schema.WidthFull).
		NavigationBadgeFunc(WeekBadge(newsroom.Words.Label("calendar.this_week"))).
		Handler(MoveMeetup{})
}

// Component returns the name that the demo's asset module registers the
// page's component under.
func (CalendarPage) Component() string { return "Calendar" }

// Slug returns the page's path under the panel.
func (CalendarPage) Slug() string { return "calendar" }

// Title returns the page's title.
func (CalendarPage) Title(ctx context.Context) string {
	return newsroom.Words.Message(ctx, "calendar.title")
}

// Authorize lets every staff member open the calendar.
func (CalendarPage) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewPanel()(ctx, user)
}

// Props returns the month that query asks for, or else the current month,
// as the user sees it in the panel's time zone.
func (c CalendarPage) Props(ctx context.Context, user *models.User, query CalendarQuery) (CalendarProps, error) {
	zone := i18n.Timezone(ctx)
	first, err := date.Parse(query.Month + "-01")
	if err != nil {
		today := date.TodayIn(ctx, zone)
		first = date.Date{Year: today.Year, Month: today.Month, Day: 1}
	}
	from, to := first.In(zone).UTC(), first.AddMonths(1).In(zone).UTC()
	var posts []models.Post
	if c.posts != nil {
		scoped, err := c.posts.ScopedQuery(ctx)
		if err != nil {
			return CalendarProps{}, err
		}
		if posts, err = scoped.
			WhereEq("published", true).
			WhereGe("published_at", from).
			WhereLt("published_at", to).
			Get(ctx); err != nil {
			return CalendarProps{}, err
		}
	}
	meetups, err := model.Query[models.Meetup]().WhereGe("starts_at", from).WhereLt("starts_at", to).Get(ctx)
	if err != nil {
		return CalendarProps{}, err
	}

	var events []timedEvent
	for _, post := range posts {
		if post.PublishedAt == nil {
			continue
		}
		url, err := c.postURL(ctx, user, &post)
		if err != nil {
			return CalendarProps{}, err
		}
		events = append(events, timedEvent{*post.PublishedAt, newEvent("post", post.Title, *post.PublishedAt, url, nil)})
	}
	for _, meetup := range meetups {
		event := newEvent("meetup", meetup.Title, meetup.StartsAt, nil, nil)
		organises := false
		if c.meetups != nil {
			if organises, err = auth.Allows(ctx, user, policies.UpdateMeetup(&meetup)); err != nil {
				return CalendarProps{}, err
			}
		}
		if organises {
			url, err := c.meetups.EditURL(ctx, &meetup)
			if err != nil {
				return CalendarProps{}, err
			}
			event.URL, event.Meetup = &url, &meetup.ID
		}
		events = append(events, timedEvent{meetup.StartsAt, event})
	}
	slices.SortStableFunc(events, func(a, b timedEvent) int { return a.at.Compare(b.at) })

	props := CalendarProps{
		Month:         first.Format("2006-01"),
		PreviousMonth: first.AddMonths(-1).Format("2006-01"),
		NextMonth:     first.AddMonths(1).Format("2006-01"),
		Weeks:         weeks(first, events, zone),
		Words:         calendarWords(ctx),
	}
	if c.meetups != nil && canMoveMeetups(user) {
		url, err := halogen.HandlerURL(ctx, c, MoveMeetup{})
		if err != nil {
			return CalendarProps{}, err
		}
		props.MoveURL = &url
	}

	return props, nil
}

// A contributor opens no View page, so their own post leads to its edit page.
func (c CalendarPage) postURL(ctx context.Context, user *models.User, post *models.Post) (*string, error) {
	views, err := auth.Allows(ctx, user, policies.ViewPost(post))
	if err != nil {
		return nil, err
	}
	if views {
		url, err := c.posts.ViewURL(ctx, post)
		return &url, err
	}
	edits, err := auth.Allows(ctx, user, policies.UpdatePost(post))
	if err != nil || !edits {
		return nil, err
	}
	url, err := c.posts.EditURL(ctx, post)

	return &url, err
}

type timedEvent struct {
	at    time.Time
	event CalendarEvent
}

func newEvent(kind, title string, at time.Time, url *string, meetup *int64) CalendarEvent {
	return CalendarEvent{Kind: kind, Title: title, At: at.UTC().Format(time.RFC3339Nano), URL: url, Meetup: meetup}
}

// Whole weeks from Monday to Sunday, so the first and the last reach into the months beside.
func weeks(first date.Date, events []timedEvent, zone *time.Location) [][]CalendarDay {
	last := first.AddMonths(1).AddDays(-1)
	monday := first.AddDays(-sinceMonday(first))
	sunday := last.AddDays(6 - sinceMonday(last))
	var weeks [][]CalendarDay
	for day := monday; !day.After(sunday); day = day.AddDays(1) {
		cell := CalendarDay{Date: day.String(), InMonth: day.Year == first.Year && day.Month == first.Month, Events: []CalendarEvent{}}
		for len(events) > 0 && date.Of(events[0].at.In(zone)) == day {
			cell.Events = append(cell.Events, events[0].event)
			events = events[1:]
		}
		if sinceMonday(day) == 0 {
			weeks = append(weeks, nil)
		}
		weeks[len(weeks)-1] = append(weeks[len(weeks)-1], cell)
	}

	return weeks
}

func sinceMonday(day date.Date) int {
	return (int(day.Weekday()) + 6) % 7
}

// WeekBadge returns the badge that counts the meetups of the next seven
// days, which organisers and writers plan around, from today in the panel's
// time zone, with tooltip, which each panel words in its own language: words,
// or a catalog's label.
func WeekBadge[T i18n.Words](tooltip T) func(ctx context.Context, user *models.User) (*schema.NavigationBadge, error) {
	return func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
		var words string
		switch tooltip := any(tooltip).(type) {
		case i18n.Label:
			words = tooltip.Message(ctx)
		case string:
			words = tooltip
		}
		return weekBadge(ctx, words)
	}
}

func weekBadge(ctx context.Context, tooltip string) (*schema.NavigationBadge, error) {
	zone := i18n.Timezone(ctx)
	today := date.TodayIn(ctx, zone)
	meetups, err := model.Query[models.Meetup]().
		WhereGe("starts_at", today.In(zone).UTC()).
		WhereLt("starts_at", today.AddDays(7).In(zone).UTC()).
		Count(ctx)
	if err != nil || meetups == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: fmt.Sprint(meetups), Tooltip: &tooltip}, nil
}

// MoveMeetupInput is the meetup that an organiser drops on another day of
// the calendar, and that day.
type MoveMeetupInput struct {
	Meetup int64     `json:"meetup"`
	Day    date.Date `json:"day"`
}

// Rules requires the meetup and a day written as 2026-12-10.
func (in *MoveMeetupInput) Rules() validation.Rules {
	return validation.For(in, rule.Field(&in.Meetup, rule.Required), rule.Field(&in.Day, rule.Required))
}

// MovedMeetup is what the calendar tells the organiser once the meetup
// moved.
type MovedMeetup struct {
	Message string `json:"message"`
}

// MoveMeetup moves a meetup to the day that an organiser drops it on, at the
// same time of day in the panel's time zone, with its end and its
// registration's close by as many days.
type MoveMeetup struct{}

// Name returns the handler's path under the Calendar.
func (MoveMeetup) Name() string { return "move-meetup" }

// Authorize lets the community team move meetups.
func (MoveMeetup) Authorize(ctx context.Context, user *models.User) error {
	if canMoveMeetups(user) {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.community_organises_meetups"))
}

// Handle moves the meetup under the meetups' policy.
func (MoveMeetup) Handle(ctx context.Context, user *models.User, input MoveMeetupInput) (MovedMeetup, error) {
	meetup, err := model.Find[models.Meetup](ctx, input.Meetup)
	if err != nil {
		return MovedMeetup{}, err
	}
	if err := auth.AuthorizeFor(ctx, user, policies.UpdateMeetup(&meetup)); err != nil {
		return MovedMeetup{}, err
	}
	zone := i18n.Timezone(ctx)
	days := date.Of(meetup.StartsAt.In(zone)).DaysUntil(input.Day)
	shift := func(at time.Time) time.Time { return at.In(zone).AddDate(0, 0, days).UTC() }
	shiftNull := func(at *time.Time) *time.Time {
		if at == nil {
			return nil
		}
		return new(shift(*at))
	}
	err = model.Update(ctx, &meetup, db.Values{
		"starts_at":              shift(meetup.StartsAt),
		"ends_at":                shiftNull(meetup.EndsAt),
		"registration_closes_at": shiftNull(meetup.RegistrationClosesAt),
	})
	if err != nil {
		return MovedMeetup{}, err
	}

	moved := newsroom.Words.MessageWith(ctx, "calendar.moved", map[string]string{
		"title": meetup.Title, "day": input.Day.Format("Monday 2 January"), "date": input.Day.Format("2/1"),
	})

	return MovedMeetup{Message: moved}, nil
}

func canMoveMeetups(user *models.User) bool {
	return user.Role.CanModerate()
}
