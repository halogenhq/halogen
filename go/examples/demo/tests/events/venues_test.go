package events

import (
	"encoding/json/jsontext"
	"maps"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func venue(name, city string, fields map[string]any) map[string]any {
	input := map[string]any{"name": name, "capacity": 80, "address": "12 Lý Thái Tổ", "city": city, "country_code": "VN"}
	maps.Copy(input, fields)

	return input
}

func venueNamed(t *testing.T, client *laraveltest.Client, name string) models.Venue {
	t.Helper()
	found, err := model.Query[models.Venue]().WhereEq("name", name).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return found
}

func optionForm(t *testing.T, browser *webtest.Client, venue models.Venue) (schema.OptionForm, map[string]jsontext.Value) {
	t.Helper()
	answer := browser.Get("/admin/forge/meetups/fields/venue_id/option-form/" + itoa(venue.ID)).AssertOK()
	if err := halogentest.Validate("schema.schema.json#/$defs/OptionForm", []byte(answer.Body)); err != nil {
		t.Error(err)
	}
	modal := answer.JSON[schema.OptionForm]()
	record, _ := modal.Record.Value()

	return modal, record
}

func TestAModeratorBooksAVenueFromTheMeetupAndFixesItsDetails(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	select_ := halogentest.ReadFormPage(t, organiser.Get("/admin/forge/meetups/create").AssertOK()).Field("venue_id")
	if select_["createOptionForm"] != true || select_["editOptionForm"] != true {
		t.Errorf("the venue select is %v", select_)
	}

	// The new venue saves through the venue resource and comes back
	// labelled as the select labels it.
	organiser.From("/admin/forge/meetups/create").
		PostJSON("/admin/forge/meetups/fields/venue_id/option-form", venue("Toong Hoàn Kiếm", "Hà Nội", nil)).
		AssertOK().
		AssertFlash("option.label", "Toong Hoàn Kiếm (Hà Nội)")
	booked := venueNamed(t, client, "Toong Hoàn Kiếm")

	// The edit modal starts from the venue, and its save relabels the
	// choice.
	modal, record := optionForm(t, organiser, booked)
	// The moderator reads the panel in Vietnamese.
	if modal.Heading != "Sửa địa điểm" || !strings.Contains(string(record["name"]), "Toong Hoàn Kiếm") {
		t.Errorf("the modal is %q over %v", modal.Heading, record)
	}
	organiser.From("/admin/forge/meetups/create").
		PatchJSON("/admin/forge/meetups/fields/venue_id/option-form/"+itoa(booked.ID), venue("Toong Hoàn Kiếm", "Hanoi", nil)).
		AssertOK().
		AssertFlash("option.value", itoa(booked.ID)).
		AssertFlash("option.label", "Toong Hoàn Kiếm (Hanoi)")
	if city := venueNamed(t, client, "Toong Hoàn Kiếm").City; city != "Hanoi" {
		t.Errorf("the venue's city is %s", city)
	}
}

func TestAVenueBookedFromAMeetupTakesWhatTheNightNeeds(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	answer := moderator.Get("/admin/forge/meetups/fields/venue_id/option-form").AssertOK()
	if err := halogentest.Validate("schema.schema.json#/$defs/OptionForm", []byte(answer.Body)); err != nil {
		t.Error(err)
	}
	modal := answer.JSON[schema.OptionForm]()
	if modal.Heading != "Tạo địa điểm" || modal.Resource != "venues" {
		t.Errorf("the modal is %q of %s", modal.Heading, modal.Resource)
	}
	var fields []string
	for _, component := range modal.Form.Components {
		fields = append(fields, strings.Trim(string(component.Props["name"]), `"`))
	}
	if !slices.Equal(fields, []string{"name", "capacity", "address", "city", "country_code"}) {
		t.Errorf("the booking form's fields are %v", fields)
	}

	// The venue saves through the venue resource, which leaves what the form
	// doesn't ask for.
	moderator.From("/admin/forge/meetups/create").
		PostJSON("/admin/forge/meetups/fields/venue_id/option-form", venue("Toong Hoàn Kiếm", "Hà Nội", map[string]any{
			"details": [][2]string{{"Door code", "2468#"}},
		})).
		AssertOK().
		AssertFlash("option.label", "Toong Hoàn Kiếm (Hà Nội)")
	if booked := venueNamed(t, client, "Toong Hoàn Kiếm"); len(booked.Details.V) > 0 {
		t.Errorf("the booked venue holds the details %v", booked.Details.V)
	}

	// The form's own rules hold.
	moderator.WithHeader("Accept", "application/json").
		PostJSON("/admin/forge/meetups/fields/venue_id/option-form", venue("Elsewhere", "Huế", map[string]any{"country_code": "FR"})).
		AssertUnprocessable().
		AssertInvalid("country_code")
	if found, err := model.Query[models.Venue]().WhereEq("name", "Elsewhere").Exists(client.Context()); err != nil || found {
		t.Errorf("the venue in France is booked: %v, %v", found, err)
	}
}

func TestTheVenueModalKeepsTheDoorCodeWithTheCommunityTeam(t *testing.T) {
	client := tests.New(t)
	loft := venueNamed(t, client, "The Forge Loft")
	editor := tests.As(t, client, models.RoleEditor)

	// An editor may fix the venue, but its modal carries neither the
	// details' field nor their values.
	modal, record := optionForm(t, editor, loft)
	if details, ok := record["details"]; ok {
		t.Errorf("the editor's modal holds the details: %s", details)
	}
	for _, component := range modal.Form.Components {
		if strings.Contains(string(component.Props["name"]), "details") {
			t.Errorf("the editor's modal has the details' field")
		}
	}
	// Its photos upload for the venue it edits.
	if modal.Resource != "venues" || modal.RecordKey == nil || *modal.RecordKey != itoa(loft.ID) {
		t.Errorf("the modal uploads for %s %v", modal.Resource, modal.RecordKey)
	}
	if photo := modal.FileURLs["photos"]["venues/hanoi-1.jpg"]; !strings.HasSuffix(photo, "/venues/hanoi-1.jpg") {
		t.Errorf("the first photo's URL is %q", photo)
	}

	_, record = optionForm(t, tests.As(t, client, models.RoleModerator), loft)
	if details := record["details"]; !strings.Contains(string(details), `["Door code","2468#"]`) {
		t.Errorf("the moderator's modal holds the details %s", details)
	}
}

func TestAViewerBooksNoVenueFromTheMeetup(t *testing.T) {
	client := tests.New(t)
	loft := venueNamed(t, client, "The Forge Loft")
	viewer := tests.As(t, client, models.RoleViewer)
	viewer.PostJSON("/admin/forge/meetups/fields/venue_id/option-form", venue("Elsewhere", "Huế", nil)).AssertForbidden()
	viewer.Get("/admin/forge/meetups/fields/venue_id/option-form/" + itoa(loft.ID)).AssertForbidden()
	viewer.WithoutRedirects().From("/admin/forge/meetups").
		PatchJSON("/admin/forge/meetups/fields/venue_id/option-form/"+itoa(loft.ID), venue("Elsewhere", "Huế", nil)).
		AssertRedirect("/admin/forge/meetups")
	if name := venueNamed(t, client, "The Forge Loft").Name; name != "The Forge Loft" {
		t.Errorf("the viewer renamed the venue %s", name)
	}
}

func TestTheVenueFormWritesItsLogisticsAndItsPhotos(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	photo := organiser.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"resource": {"venues"}, "field": {"photos"}}.Encode(), nil, webtest.FakeImage("file", "loft.png", 64, 48)).
		AssertOK().
		JSON[map[string]string]()["token"]
	organiser.WithoutRedirects().PostJSON("/admin/forge/venues", venue("Hue Hall", "Huế", map[string]any{
		"postal_code": "530000",
		"phone":       "+84 234 382 0100",
		"website":     "https://hall.theforge.example",
		"amenities":   []string{"wifi", "projector"},
		"details":     [][2]string{{"Wi-Fi", "Hall-Guest"}, {"Door code", "2468#"}},
		"photos":      []string{photo},
	})).AssertFound()

	hall := venueNamed(t, client, "Hue Hall")
	if hall.City != "Huế" || hall.PostalCode == nil || *hall.PostalCode != "530000" {
		t.Errorf("the venue is in %s, %v", hall.City, hall.PostalCode)
	}
	if !slices.Equal(hall.Amenities.V, []models.Amenity{models.AmenityWifi, models.AmenityProjector}) {
		t.Errorf("the venue's amenities are %v", hall.Amenities.V)
	}
	if !slices.Equal(hall.Details.V, [][2]string{{"Wi-Fi", "Hall-Guest"}, {"Door code", "2468#"}}) {
		t.Errorf("the venue's details are %v", hall.Details.V)
	}
	if len(hall.Photos.V) != 1 || !strings.HasPrefix(hall.Photos.V[0], "venues/") {
		t.Fatalf("the venue's photos are %v", hall.Photos.V)
	}
	client.Disk("public").AssertExists(hall.Photos.V[0])

	// The team moves the door code first, as the organiser opens the door
	// before they need the Wi-Fi.
	reordered := [][2]string{{"Door code", "2468#"}, {"Wi-Fi", "Hall-Guest"}}
	edit := "/admin/forge/venues/" + itoa(hall.ID)
	organiser.WithoutRedirects().From(edit+"/edit").
		PatchJSON(edit, venue("Hue Hall", "Huế", map[string]any{"details": reordered})).
		AssertFound()
	if got := venueNamed(t, client, "Hue Hall").Details.V; !slices.Equal(got, reordered) {
		t.Errorf("the reordered details are %v", got)
	}
	organiser.Get(edit+"/edit").AssertOK().
		AssertProp("record.details.0.0", "Door code").
		AssertProp("record.details.1.0", "Wi-Fi")

	for field, value := range map[string]any{
		"postal_code":  "1000",
		"phone":        "+1 415 555 2671",
		"country_code": "US",
		"website":      "hall.theforge.example",
		"amenities":    []string{"sauna"},
		"capacity":     0,
	} {
		organiser.WithHeader("Accept", "application/json").
			PatchJSON(edit, venue("Hue Hall", "Huế", map[string]any{field: value})).
			AssertUnprocessable().
			AssertInvalid(field)
	}
	// A pair is a key and a text, and the field fails as one, where the page
	// shows its error.
	for _, details := range []any{[][]any{{"Floor", 2}}, [][]string{{"Floor"}}, map[string]string{"Floor": "2"}} {
		organiser.WithHeader("Accept", "application/json").
			PatchJSON(edit, venue("Hue Hall", "Huế", map[string]any{"details": details})).
			AssertUnprocessable().
			AssertInvalid("details").
			AssertValid("details.0.0", "details.0.1")
	}
}

func TestTheViewPageShowsTheLogisticsAndKeepsTheDetailsWithTheCommunityTeam(t *testing.T) {
	client := tests.New(t)
	loft := venueNamed(t, client, "The Forge Loft")
	show := "/admin/forge/venues/" + itoa(loft.ID)
	page := tests.As(t, client, models.RoleModerator).Get(show).AssertOK().
		AssertProp("record.details.0.0", "Door code").
		AssertProp("record.details.0.1", "2468#").
		AssertProp("record.name", "The Forge Loft")
	// The photos are paths on the public disk, which the page sends as their
	// public URLs.
	photos := page.Prop[[]string]("record.photos")
	if len(photos) != 2 || !strings.HasSuffix(photos[0], "/venues/hanoi-1.jpg") || strings.Contains(photos[0], "signature=") {
		t.Errorf("the photos are %v", photos)
	}

	// The door code and the Wi-Fi stay with the community team: a board
	// member reads the rest.
	viewer := tests.As(t, client, models.RoleViewer)
	viewer.Get(show).AssertOK().
		AssertPropMissing("record.details").
		AssertProp("record.city", "Hanoi")
}

func TestTheVenuesShowAsCardsThatTheBrowserSortsAndSearches(t *testing.T) {
	client := tests.New(t)
	moderator := client.ActingAs(tests.Staff(t, client.Context(), models.RoleModerator))
	venues, err := model.Query[models.Venue]().Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	list := moderator.Get("/admin/forge/venues").AssertOK().
		AssertProp("resource.table.clientSide", true).
		AssertProp("resource.table.contentGrid", map[string]any{"default": float64(1), "3xl": float64(2), "5xl": float64(3)}).
		AssertProp("resource.table.columnsLayout.1.type", "split").
		AssertProp("resource.table.columnsLayout.1.from", "xs").
		AssertProp("resource.table.columnsLayout.1.components.0.type", "stack").
		AssertProp("resource.table.columnsLayout.1.components.0.components.1.name", "city")
	halogentest.ReadList(t, list).AssertCountTableRecords(venues)
}
