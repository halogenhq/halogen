package events

import (
	"reflect"
	"slices"
	"testing"
	"time"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// rows returns the list's rows by their titles, and the titles in the
// list's order.
func rows(list *webtest.Response) (map[string]map[string]any, []string) {
	byTitle := map[string]map[string]any{}
	var titles []string
	for _, record := range list.Prop[[]map[string]any]("records.data") {
		title, _ := record["title"].(string)
		byTitle[title] = record
		titles = append(titles, title)
	}

	return byTitle, titles
}

// column returns the list's column named name.
func column(t *testing.T, list *webtest.Response, name string) map[string]any {
	t.Helper()
	for _, shown := range list.Prop[[]map[string]any]("resource.table.columns") {
		if shown["name"] == name {
			return shown
		}
	}
	t.Fatalf("the list has no %s column", name)

	return nil
}

func createMeetups(t *testing.T, client *laraveltest.Client, meetups ...*models.Meetup) {
	t.Helper()
	for _, meetup := range meetups {
		if err := model.Create(client.Context(), meetup); err != nil {
			t.Fatal(err)
		}
	}
}

func TestOrganisersFindTheMeetupsInACityByTheirVenue(t *testing.T) {
	client := tests.New(t)
	loft := models.Venue{Name: "The rooftop loft", City: "Hanoi", Address: "1 Tràng Tiền", CountryCode: "VN", Capacity: 40}
	hub := models.Venue{Name: "Beach Hub", City: "Da Nang", Address: "1 Võ Nguyên Giáp", CountryCode: "VN", Capacity: 40}
	for _, place := range []*models.Venue{&loft, &hub} {
		if err := model.Create(client.Context(), place); err != nil {
			t.Fatal(err)
		}
	}
	hanoi := models.Meetup{Title: "Rust night", VenueID: &loft.ID, StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	danang := models.Meetup{Title: "Go night", VenueID: &hub.ID, StartsAt: time.Now().Add(14 * 24 * time.Hour)}
	createMeetups(t, client, &hanoi, &danang)

	// The list shows the venue's name alone, and the search looks in its
	// city too.
	list := tests.As(t, client, models.RoleViewer).Get("/admin/forge/meetups?search=nang&per_page=100").AssertOK().
		AssertPropMissing("records.data.0.venue__city")
	halogentest.ReadList(t, list).AssertCanSeeTableRecords(danang.ID).AssertCanNotSeeTableRecords(hanoi.ID)
}

func TestTheListShowsUpcomingMeetupsByStart(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	viewer := tests.As(t, client, models.RoleViewer)
	loft := room(t, client, "The rooftop", 40)
	later := models.Meetup{Title: "Later", VenueID: &loft.ID, StartsAt: time.Now().Add(21 * 24 * time.Hour), Price: new(int64(150_000))}
	sooner := models.Meetup{Title: "Sooner", StartsAt: time.Now().Add(24 * time.Hour)}
	past := models.Meetup{Title: "Past", StartsAt: time.Now().Add(-7 * 24 * time.Hour)}
	createMeetups(t, client, &later, &sooner, &past)
	doors := models.AgendaItem{MeetupID: sooner.ID, Title: "Doors open", StartsAt: "18:30:00", Position: 1}
	if err := model.Create(ctx, &doors); err != nil {
		t.Fatal(err)
	}

	list := viewer.Get("/admin/forge/meetups?per_page=100").AssertOK().
		AssertProp("query.sort", []map[string]any{{"name": "next_occurrence", "descending": false}}).
		AssertProp("resource.table.filters.0.name", "upcoming").
		AssertProp("resource.table.filters.0.toggle", true).
		AssertProp("resource.table.filters.0.default", "1")
	halogentest.ReadList(t, list).
		AssertTableFilterExists("upcoming").
		AssertCanSeeTableRecords(sooner.ID, later.ID).
		AssertCanNotSeeTableRecords(past.ID)
	shown, order := rows(list)
	if slices.Index(order, "Sooner") > slices.Index(order, "Later") {
		t.Errorf("the list shows %v", order)
	}
	if shown["Sooner"]["agenda_items_exists"] != true || shown["Later"]["agenda_items_exists"] != false {
		t.Errorf("the meetups with a programme are %v and %v", shown["Sooner"]["agenda_items_exists"], shown["Later"]["agenda_items_exists"])
	}
	if shown["Later"]["venue__name"] != "The rooftop" || shown["Later"]["price"] != float64(150_000) {
		t.Errorf("the later meetup is %v", shown["Later"])
	}
	// The Agenda column shows whether a meetup has a programme as a check
	// or a cross.
	if agenda := column(t, list, "agenda_items_exists"); agenda["component"] != "IconColumn" || agenda["label"] != "Agenda" || agenda["boolean"] != true {
		t.Errorf("the Agenda column is %v", agenda)
	}
	// The Where column names its camera or its pin on hover, and to a
	// screen reader.
	where := column(t, list, "online")
	if labels, _ := where["labels"].([]any); where["iconOnly"] != true || len(labels) != 2 {
		t.Errorf("the Where column is %v", where)
	}

	// Turning the filter off lists the past meetups too, after the
	// upcoming ones.
	all := viewer.Get("/admin/forge/meetups?filter[upcoming]=false&per_page=100").AssertOK()
	halogentest.ReadList(t, all).AssertCanSeeTableRecords(sooner.ID, later.ID, past.ID)
	if _, order := rows(all); slices.Index(order, "Sooner") >= slices.Index(order, "Later") || slices.Index(order, "Later") >= slices.Index(order, "Past") {
		t.Errorf("the whole list shows %v", order)
	}
}

func TestAStreamedMeetupsWhereCellOpensItsStreamAndItsFooterCountsThem(t *testing.T) {
	client := tests.New(t)
	streamed := models.Meetup{Title: "Rust night", StartsAt: time.Now().Add(7 * 24 * time.Hour), Online: true, StreamURL: new("https://stream.example/rust-night")}
	inTheRoom := models.Meetup{Title: "Go night", StartsAt: time.Now().Add(14 * 24 * time.Hour), StreamURL: new("https://stream.example/go-night")}
	createMeetups(t, client, &streamed, &inTheRoom)

	// The camera links to the stream, in a new tab. A meetup in the room
	// only keeps its row's link.
	list := tests.As(t, client, models.RoleViewer).Get("/admin/forge/meetups?per_page=100").AssertOK()
	shown, _ := rows(list)
	if cells, _ := shown["Rust night"]["$cells"].(map[string]any); cells == nil || cells["online"] == nil || cells["online"].(map[string]any)["url"] != "https://stream.example/rust-night" {
		t.Errorf("the streamed meetup's cells are %v", shown["Rust night"]["$cells"])
	}
	if cells, _ := shown["Go night"]["$cells"].(map[string]any); cells != nil && cells["online"] != nil {
		t.Errorf("the meetup in the room links its Where cell: %v", cells["online"])
	}
	if where := column(t, list, "online"); where["openUrlInNewTab"] != true {
		t.Errorf("the Where column is %v", where)
	}
	// The column's footer counts the meetups that stream and those in the
	// room alone: the new two beside the seed's three upcoming ones.
	list.ReloadOnly("allSummaries").AssertProp("allSummaries.online", map[string]any{
		"count": float64(5),
		"icons": []any{map[string]any{"value": true, "count": float64(1)}, map[string]any{"value": false, "count": float64(4)}},
	})
}

func TestTheListFillsABarAsTheSponsorsTakeAMeetupsSeats(t *testing.T) {
	client := tests.New(t)
	soon := time.Now().Add(24 * time.Hour)
	full := models.Meetup{Title: "Full house", StartsAt: soon, Capacity: new(int32(20)), ReservedSeats: 20}
	half := models.Meetup{Title: "Half sponsored", StartsAt: soon, Capacity: new(int32(20)), ReservedSeats: 10}
	open := models.Meetup{Title: "Open seats", StartsAt: soon, Capacity: new(int32(20))}
	unlimited := models.Meetup{Title: "Unlimited seats", StartsAt: soon}
	createMeetups(t, client, &full, &half, &open, &unlimited)

	shown, _ := rows(tests.As(t, client, models.RoleViewer).Get("/admin/forge/meetups?per_page=100").AssertOK())
	limited := map[string]any{"reserved_seats": 20.0}
	for title, want := range map[string]struct {
		reserved   float64
		max, cells any
	}{
		"Full house":     {20, limited, nil},
		"Half sponsored": {10, limited, nil},
		"Open seats":     {0, limited, nil},
		// A meetup without a limit fills nothing, and says so.
		"Unlimited seats": {0, nil, map[string]any{"reserved_seats": map[string]any{"description": "Unlimited"}}},
	} {
		row := shown[title]
		if row["reserved_seats"] != want.reserved || !reflect.DeepEqual(row["$maxValues"], want.max) || !reflect.DeepEqual(row["$cells"], want.cells) {
			t.Errorf("the seats of %s show %v of %v, with %v", title, row["reserved_seats"], row["$maxValues"], row["$cells"])
		}
	}
}
