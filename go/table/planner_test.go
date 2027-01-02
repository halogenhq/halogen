package table_test

import (
	"context"
	"encoding/json/v2"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type room struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type booking struct {
	ID       int64      `json:"id"`
	Title    string     `json:"title"`
	RoomID   *int64     `json:"room_id"`
	StartsAt time.Time  `json:"starts_at"`
	EndsAt   *time.Time `json:"ends_at"`
	ClearsAt *time.Time `json:"clears_at"`
	Opens    date.Date  `json:"opens"`
	Closes   *date.Date `json:"closes"`

	Room *room `json:"room,omitzero" model:"belongs_to"`
}

func bindPlanner(t *testing.T, build func(b *booking) *table.Planner) (*bind.Table, error) {
	t.Helper()
	probe, b := bindProbe[booking]()
	bound, err := table.New(table.NewTextColumn(&b.Title)).Planner(build(b)).BindTable(probe, "")

	return &bound, err
}

func TestAPlannerNamesItsColumnsItsHoursAndWhatTheyHold(t *testing.T) {
	for want, build := range map[string]func(b *booking) *table.Planner{
		`{"color":"success","defaultView":"week","end":"ends_at","hours":{"from":"08:00","until":"24:00"},"row":"room_id","start":"starts_at","title":"title","withoutMoves":true}`: func(b *booking) *table.Planner {
			return table.NewPlanner(&b.StartsAt).End(&b.EndsAt).Relationship(&b.Room, &b.Room.Name).Title(&b.Title).
				Color(schema.ColorSuccess).DefaultView(schema.PlannerViewWeek).Hours("08:00", "00:00").WithoutMoves()
		},
		`{"row":"room_id","start":"opens","withoutTime":true}`: func(b *booking) *table.Planner {
			return table.NewPlanner(&b.Opens).Relationship(&b.Room, &b.Room.Name)
		},
	} {
		bound, err := bindPlanner(t, build)
		if err != nil {
			t.Fatal(err)
		}
		if got, err := json.Marshal(bound.Schema.Planner); err != nil || string(got) != want {
			t.Errorf("the planner is %s, want %s (%v)", got, want, err)
		}
	}
}

func TestAPlannerColorsARecordInItsRowAlone(t *testing.T) {
	bound, err := bindPlanner(t, func(b *booking) *table.Planner {
		return table.NewPlanner(&b.StartsAt).Relationship(&b.Room, &b.Room.Name).ColorFunc(func(b *booking) schema.Color {
			if b.Title == "Repairs" {
				return schema.ColorWarning
			}
			return ""
		})
	})
	if err != nil {
		t.Fatal(err)
	}
	onPlanner := schema.TableQuery{Layout: schema.ListLayoutPlanner}
	if color := bound.LayoutColor(onPlanner, &booking{Title: "Repairs"}); color != schema.ColorWarning {
		t.Errorf("the planner gives repairs %q", color)
	}
	if color := bound.LayoutColor(onPlanner, &booking{Title: "Talk"}); color != "" {
		t.Errorf("the planner gives a talk %q", color)
	}
	if color := bound.LayoutColor(schema.TableQuery{Layout: schema.ListLayoutCalendar}, &booking{Title: "Repairs"}); color != "" {
		t.Errorf("the calendar gives repairs %q", color)
	}
}

func TestAPlannerRefusesWhatItCantShow(t *testing.T) {
	rows := func(b *booking) *table.Planner {
		return table.NewPlanner(&b.StartsAt).Relationship(&b.Room, &b.Room.Name)
	}
	for problem, build := range map[string]func(b *booking) *table.Planner{
		"its Planner has no rows: set them with Relationship": func(b *booking) *table.Planner {
			return table.NewPlanner(&b.StartsAt)
		},
		"its Planner reads the title column, whose type string is neither a time.Time nor a date.Date": func(b *booking) *table.Planner {
			return table.NewPlanner(&b.Title)
		},
		"starts a record at starts_at and ends it at closes, one a date and the other an instant": func(b *booking) *table.Planner {
			return rows(b).End(&b.Closes)
		},
		"its Planner's ColorFunc reads a *room, but the table lists booking: write it over *booking": func(b *booking) *table.Planner {
			return rows(b).ColorFunc(func(*room) schema.Color { return "" })
		},
		"which have no hours for a day to show": func(b *booking) *table.Planner {
			return table.NewPlanner(&b.Opens).Relationship(&b.Room, &b.Room.Name).DefaultView(schema.PlannerViewDay)
		},
		"which have no hours: remove Hours": func(b *booking) *table.Planner {
			return table.NewPlanner(&b.Opens).Relationship(&b.Room, &b.Room.Name).Hours("08:00", "18:00")
		},
		"write each as a time of the day": func(b *booking) *table.Planner { return rows(b).Hours("8:00", "18:00") },
		"which isn't after 18:00":         func(b *booking) *table.Planner { return rows(b).Hours("18:00", "08:00") },
		"its Planner shows 0 rows":        func(b *booking) *table.Planner { return rows(b).OptionsLimit(0) },
		"write it over []int64 and time.Time": func(b *booking) *table.Planner {
			return rows(b).UnavailableFunc(func(context.Context, []string, time.Time, time.Time) ([]table.Unavailable[string, time.Time], error) {
				return nil, nil
			})
		},
	} {
		if _, err := bindPlanner(t, build); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the table binds without %q: %v", problem, err)
		}
	}

	probe, b := bindProbe[booking]()
	moves := table.New(table.NewTextColumn(&b.Title)).Calendar(table.NewCalendar(&b.StartsAt).End(&b.ClearsAt)).Planner(rows(b).End(&b.EndsAt))
	if _, err := moves.BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "a move writes one end") {
		t.Errorf("a move has two ends: %v", err)
	}
	probe, b = bindProbe[booking]()
	if _, err := table.New(table.NewTextColumn(&b.Title)).CursorPaginate().Planner(rows(b)).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "its Planner shows every record of its days at once") {
		t.Errorf("a table that pages by cursor has a planner: %v", err)
	}
}

func TestAPlannerReadsTheDaysThatItsViewMayShow(t *testing.T) {
	day := date.Date{Year: 2027, Month: time.January, Day: 4}
	for view, want := range map[schema.PlannerView][2]string{
		schema.PlannerViewDay:   {"2027-01-04", "2027-01-05"},
		schema.PlannerViewWeek:  {"2026-12-29", "2027-01-11"},
		schema.PlannerViewMonth: {"2027-01-01", "2027-02-01"},
	} {
		from, until := bind.PlannerDays(view, day)
		if got := [2]string{from.String(), until.String()}; got != want {
			t.Errorf("the %s reads %v, want %v", view, got, want)
		}
	}
}

func TestAQueryShowsThePlannerOnItsViewAndDate(t *testing.T) {
	times, err := bindPlanner(t, func(b *booking) *table.Planner {
		return table.NewPlanner(&b.StartsAt).Relationship(&b.Room, &b.Room.Name)
	})
	if err != nil {
		t.Fatal(err)
	}
	dates, err := bindPlanner(t, func(b *booking) *table.Planner {
		return table.NewPlanner(&b.Opens).Relationship(&b.Room, &b.Room.Name)
	})
	if err != nil {
		t.Fatal(err)
	}
	query := bind.ParseQuery("layout=planner&planner=week&date=2027-01-04&page=3&limits[a]=2", times)
	if query.Layout != schema.ListLayoutPlanner || query.Planner != schema.PlannerViewWeek || query.Date != "2027-01-04" || query.Page != nil || query.Limits != nil {
		t.Errorf("the query is %+v", query)
	}
	if query := bind.ParseQuery("layout=planner&planner=agenda&date=soon", times); query.Planner != schema.PlannerViewDay || query.Date != "" {
		t.Errorf("a query of what the planner doesn't know is %+v", query)
	}
	if query := bind.ParseQuery("layout=planner&planner=day", dates); query.Planner != schema.PlannerViewWeek {
		t.Errorf("a planner of dates shows the %s", query.Planner)
	}
	if query := bind.ParseQuery("planner=week&date=2027-01-04", times); query.Planner != "" || query.Date != "" {
		t.Errorf("a query of the rows names a planner: %+v", query)
	}
	if kept := bind.ViewQuery("layout=planner&planner=week&date=2027-01-04", times, nil); kept != "layout=planner&planner=week" {
		t.Errorf("a saved view keeps %q", kept)
	}
}

func TestAPlannersRowTellsWhenItIsntFree(t *testing.T) {
	lane := func(key, label string) bind.Lane { return bind.Lane{Value: &key, Label: &label} }
	lanes := []bind.Lane{{}, lane("7", "Loft"), lane("9", "Studio")}
	for _, test := range []struct {
		query, want string
		build       func(b *booking) *table.Planner
	}{
		{
			"layout=planner&date=2027-01-04",
			`[{"value":null},{"label":"Loft","unavailable":[{"end":"2027-01-05T00:00:00Z","start":"2027-01-04T00:00:00Z"}],"value":"7"},{"label":"Studio","value":"9"}]`,
			func(b *booking) *table.Planner {
				return table.NewPlanner(&b.StartsAt).Relationship(&b.Room, &b.Room.Name).
					UnavailableFunc(func(_ context.Context, rooms []int64, from, until time.Time) ([]table.Unavailable[int64, time.Time], error) {
						if !slices.Equal(rooms, []int64{7, 9}) {
							t.Errorf("the planner asks for the rooms %v", rooms)
						}
						return []table.Unavailable[int64, time.Time]{{Row: 7, Start: from, End: until}, {Row: 8, Start: from, End: until}}, nil
					})
			},
		},
		{
			"layout=planner&planner=month&date=2027-01-04",
			`[{"value":null},{"label":"Loft","value":"7"},{"label":"Studio","unavailable":[{"end":"2027-01-31","start":"2027-01-01"}],"value":"9"}]`,
			func(b *booking) *table.Planner {
				return table.NewPlanner(&b.Opens).Relationship(&b.Room, &b.Room.Name).
					UnavailableFunc(func(_ context.Context, _ []int64, from, until date.Date) ([]table.Unavailable[int64, date.Date], error) {
						return []table.Unavailable[int64, date.Date]{{Row: 9, Start: from, End: until}}, nil
					})
			},
		},
	} {
		bound, err := bindPlanner(t, test.build)
		if err != nil {
			t.Fatal(err)
		}
		rows, err := bound.Planner.Read(context.Background(), lanes, bind.ParseQuery(test.query, bound))
		if err != nil {
			t.Fatal(err)
		}
		if got, err := json.Marshal(rows); err != nil || string(got) != test.want {
			t.Errorf("the rows are %s, want %s (%v)", got, test.want, err)
		}
	}
}

// The calendar and the planner may start a record at two columns and end it at one.
func TestAMoveReadsTheSpanOfTheColumnThatItWrites(t *testing.T) {
	probe, b := bindProbe[booking]()
	bound, err := table.New(table.NewTextColumn(&b.Title)).
		Calendar(table.NewCalendar(&b.StartsAt).End(&b.EndsAt)).
		Planner(table.NewPlanner(&b.ClearsAt).End(&b.EndsAt).Relationship(&b.Room, &b.Room.Name)).
		BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	for column, start := range map[string]string{"starts_at": "starts_at", "clears_at": "clears_at", "ends_at": "starts_at", "title": ""} {
		if span, ok := bound.SpanOf(column); span.Start != start || ok != (start != "") {
			t.Errorf("a write of %s moves a record that starts at %q (%v), not at %q", column, span.Start, ok, start)
		}
	}
}
