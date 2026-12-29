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

func room(t *testing.T, client *laraveltest.Client, name string, capacity int32) models.Venue {
	t.Helper()
	venue := models.Venue{Name: name, City: "Hà Nội", Address: "1 Tràng Tiền", CountryCode: "VN", Capacity: capacity}
	if err := model.Create(client.Context(), &venue); err != nil {
		t.Fatal(err)
	}

	return venue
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
	stored := client.Find[models.Meetup](talk.ID)
	if (stored.VenueID != nil) != (talk.VenueID != nil) || (stored.Capacity == nil) != (talk.Capacity == nil) {
		t.Errorf("the meetup changed: %+v", stored)
	}
	author := tests.As(t, client, models.RoleAuthor)
	halogentest.ResourceAt("/admin/forge/meetups").FormState(map[string]any{}).Set("venue_id", hall.ID).Send(t, author).Response.AssertForbidden()
}
