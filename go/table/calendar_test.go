package table_test

import (
	"encoding/json/v2"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type session struct {
	ID       int64      `json:"id"`
	Title    string     `json:"title"`
	StartsAt time.Time  `json:"starts_at"`
	EndsAt   *time.Time `json:"ends_at"`
	Opens    date.Date  `json:"opens"`
	Closes   *date.Date `json:"closes"`
}

func TestACalendarNamesTheColumnsOfItsRecords(t *testing.T) {
	for want, build := range map[string]func(s *session) *table.Calendar{
		`{"end":"ends_at","start":"starts_at","title":"title"}`: func(s *session) *table.Calendar {
			return table.NewCalendar(&s.StartsAt).End(&s.EndsAt).Title(&s.Title)
		},
		`{"defaultView":"week","start":"opens","withoutMoves":true,"withoutTime":true}`: func(s *session) *table.Calendar {
			return table.NewCalendar(&s.Opens).DefaultView(schema.CalendarViewWeek).WithoutMoves()
		},
	} {
		probe, s := bindProbe[session]()
		bound, err := table.New(table.NewTextColumn(&s.Title)).Calendar(build(s)).BindTable(probe, "")
		if err != nil {
			t.Fatal(err)
		}
		if got, err := json.Marshal(bound.Schema.Calendar); err != nil || string(got) != want {
			t.Errorf("the calendar is %s, want %s (%v)", got, want, err)
		}
	}
}

func TestACalendarRefusesWhatItCantShow(t *testing.T) {
	for problem, build := range map[string]func(s *session) *table.Table{
		"its Calendar reads the title column, whose type string is neither a time.Time nor a date.Date": func(s *session) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).Calendar(table.NewCalendar(&s.Title))
		},
		"starts a record at starts_at and ends it at closes, one a date and the other an instant": func(s *session) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).Calendar(table.NewCalendar(&s.StartsAt).End(&s.Closes))
		},
		"its Calendar shows every record of its days at once": func(s *session) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).CursorPaginate().Calendar(table.NewCalendar(&s.StartsAt))
		},
		"its Calendar's ColorFunc reads a *writer, but the table lists session: write it over *session": func(s *session) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).Calendar(table.NewCalendar(&s.StartsAt).ColorFunc(func(*writer) schema.Color { return "" }))
		},
	} {
		probe, s := bindProbe[session]()
		if _, err := build(s).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the table binds without %q: %v", problem, err)
		}
	}
}

func TestACalendarColorsARecordOnItsDaysAlone(t *testing.T) {
	probe, s := bindProbe[session]()
	calendar := table.NewCalendar(&s.StartsAt).ColorFunc(func(s *session) schema.Color {
		if s.Title == "Workshop" {
			return schema.ColorWarning
		}
		return ""
	})
	bound, err := table.New(table.NewTextColumn(&s.Title)).Calendar(calendar).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	onCalendar := schema.TableQuery{Layout: schema.ListLayoutCalendar}
	if color := bound.LayoutColor(onCalendar, &session{Title: "Workshop"}); color != schema.ColorWarning {
		t.Errorf("the calendar gives a workshop %q", color)
	}
	if color := bound.LayoutColor(onCalendar, &session{Title: "Talk"}); color != "" {
		t.Errorf("the calendar gives a talk %q", color)
	}
	if color := bound.LayoutColor(schema.TableQuery{}, &session{Title: "Workshop"}); color != "" {
		t.Errorf("the rows give a workshop %q", color)
	}
}

func TestACalendarThatHidesItsEndMovesNothing(t *testing.T) {
	probe, s := bindProbe[session]()
	bound, err := table.New(table.NewTextColumn(&s.Title)).Calendar(table.NewCalendar(&s.StartsAt).End(&s.EndsAt).ColorFunc(func(*session) schema.Color { return schema.ColorWarning })).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	isOut := func(name string) bool { return name == "ends_at" }
	if shown := bound.Calendar.Without(isOut); shown.Start != "starts_at" || shown.End != "" || len(shown.Editable) != 0 || shown.Color == nil {
		t.Errorf("the calendar moves %v from %s to %q", shown.Editable, shown.Start, shown.End)
	}
	if got, err := json.Marshal(bind.ShownCalendar(bound.Schema.Calendar, isOut)); err != nil || string(got) != `{"start":"starts_at","withoutMoves":true}` {
		t.Errorf("the calendar is %s (%v)", got, err)
	}
	if shown := bound.Calendar.Without(func(name string) bool { return name == "title" }); len(shown.Editable) != 2 {
		t.Errorf("a calendar that shows its end moves %v", shown.Editable)
	}
}

func TestACalendarReadsTheDaysThatItsViewMayShow(t *testing.T) {
	day := date.Date{Year: 2026, Month: time.February, Day: 18}
	for view, want := range map[schema.CalendarView][2]string{
		schema.CalendarViewMonth:  {"2026-01-25", "2026-03-08"},
		schema.CalendarViewWeek:   {"2026-02-12", "2026-02-25"},
		schema.CalendarViewDay:    {"2026-02-18", "2026-02-19"},
		schema.CalendarViewAgenda: {"2026-02-01", "2026-03-01"},
	} {
		from, until := bind.CalendarDays(view, day)
		if got := [2]string{from.String(), until.String()}; got != want {
			t.Errorf("the %s reads %v, want %v", view, got, want)
		}
	}
}

func TestAQueryShowsTheCalendarOnItsViewAndDate(t *testing.T) {
	probe, s := bindProbe[session]()
	bound, err := table.New(table.NewTextColumn(&s.Title)).Calendar(table.NewCalendar(&s.StartsAt)).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	query := bind.ParseQuery("layout=calendar&calendar=week&date=2026-02-18&page=3&limits[a]=2", &bound)
	if query.Layout != schema.ListLayoutCalendar || query.Calendar != schema.CalendarViewWeek || query.Date != "2026-02-18" || query.Page != nil || query.Limits != nil {
		t.Errorf("the query is %+v", query)
	}
	query = bind.ParseQuery("layout=calendar&calendar=decade&date=soon", &bound)
	if query.Calendar != schema.CalendarViewMonth || query.Date != "" {
		t.Errorf("a query of what the calendar doesn't know is %+v", query)
	}
	if query := bind.ParseQuery("calendar=week&date=2026-02-18", &bound); query.Calendar != "" || query.Date != "" {
		t.Errorf("a query of the rows names a calendar: %+v", query)
	}
	if kept := bind.ViewQuery("layout=calendar&calendar=week&date=2026-02-18", &bound, nil); kept != "layout=calendar&calendar=week" {
		t.Errorf("a saved view keeps %q", kept)
	}
}
