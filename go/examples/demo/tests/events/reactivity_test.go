package events

import (
	"strconv"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// room books a venue whose room holds capacity people.
func room(t *testing.T, client *laraveltest.Client, name string, capacity int32) models.Venue {
	t.Helper()
	venue := models.Venue{Name: name, City: "Hà Nội", Address: "1 Tràng Tiền", CountryCode: "VN", Capacity: capacity}
	if err := model.Create(client.Context(), &venue); err != nil {
		t.Fatal(err)
	}

	return venue
}

func TestChoosingAVenueFillsTheCapacityWithoutWriting(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	hall := room(t, client, "The hall", 120)
	before, err := model.Query[models.Meetup]().Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	halogentest.ResourceAt("/admin/forge/meetups").FormState(map[string]any{"title": "Rust Hanoi", "capacity": 30}).
		Set("venue_id", hall.ID).Send(t, organiser).
		AssertSet("capacity", 120).
		AssertNotSet("title")
	if after, _ := model.Query[models.Meetup]().Count(client.Context()); after != before {
		t.Errorf("a live update wrote a meetup: %d then %d", before, after)
	}

	// Clearing the venue keeps the capacity.
	halogentest.ResourceAt("/admin/forge/meetups").FormState(map[string]any{"capacity": 30}).
		Set("venue_id", nil).Send(t, organiser).
		AssertNotSet("capacity")
}

func TestTheEditPageFillsTheCapacityOfItsRecordAndAWriterGetsNoUpdate(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	talk, err := model.Query[models.Meetup]().OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	hall := room(t, client, "The small hall", 80)
	key := strconv.FormatInt(talk.ID, 10)

	halogentest.ResourceAt("/admin/forge/meetups").FormState(map[string]any{}).Record(key).
		Set("venue_id", hall.ID).Send(t, tests.As(t, client, models.RoleModerator)).
		AssertSet("capacity", 80)
	stored, err := model.Find[models.Meetup](ctx, talk.ID)
	if err != nil || (stored.VenueID != nil) != (talk.VenueID != nil) || (stored.Capacity == nil) != (talk.Capacity == nil) {
		t.Errorf("the meetup changed: %+v, %v", stored, err)
	}
	author := tests.As(t, client, models.RoleAuthor)
	halogentest.ResourceAt("/admin/forge/meetups").FormState(map[string]any{}).Set("venue_id", hall.ID).Send(t, author).Response.AssertForbidden()
}
