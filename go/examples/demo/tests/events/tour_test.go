package events

import (
	"strconv"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestATouringSpeakerJoinsEverySelectedMeetupOrNone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	organiser := tests.As(t, client, models.RoleModerator)
	meetups, err := model.Query[models.Meetup]().OrderBy("id").Limit(2).Get(ctx)
	if err != nil || len(meetups) < 2 {
		t.Fatalf("the seed holds %d meetups: %v", len(meetups), err)
	}
	open, full := meetups[0], meetups[1]
	seven := make([]models.Speaker, 7)
	for i := range seven {
		seven[i] = models.Speaker{Name: "Speaker " + strconv.Itoa(i+1), Topic: "Rust", Minutes: 20}
	}
	if err := model.Update(ctx, &full, db.Values{"speakers": db.JSON[[]models.Speaker]{V: seven}}); err != nil {
		t.Fatal(err)
	}
	before := len(open.Speakers.V)
	keys := []any{open.ID, full.ID}
	tour := map[string]any{"speakers": []map[string]any{
		{"name": "Ferris", "topic": "Async Rust", "minutes": 30},
		{"name": "Corro", "topic": "Unsafe Rust", "minutes": 30},
	}}

	halogentest.CallBulkAction(organiser.WithoutRedirects(), "/admin/forge/meetups", "add-speakers-to-selected", keys, tour).AssertFound()
	page := organiser.Get("/admin/forge/meetups").AssertOK()
	// The moderator reads the panel in Vietnamese.
	reason := "Danh sách diễn giả của " + full.Title + " đã đủ."
	halogentest.AssertNotification(t, page, halogen.NewNotification("Không phải buổi gặp mặt nào cũng nhận được diễn giả").
		Body("Chưa xử lý "+open.Title+": "+reason+" "+full.Title+" không thành công: "+reason).
		Status(schema.StatusDanger))
	reread := client.Find[models.Meetup](open.ID)
	if len(reread.Speakers.V) != before {
		t.Errorf("the open meetup has %d speakers after a run that rolled back, not %d", len(reread.Speakers.V), before)
	}

	one := map[string]any{"speakers": []map[string]any{{"name": "Ferris", "topic": "Async Rust", "minutes": 30}}}
	halogentest.CallBulkAction(organiser.WithoutRedirects(), "/admin/forge/meetups", "add-speakers-to-selected", keys, one).AssertFound()
	page = organiser.Get("/admin/forge/meetups").AssertOK()
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Thêm diễn giả: đã xong 2")
	if reread = client.Find[models.Meetup](full.ID); len(reread.Speakers.V) != 8 {
		t.Errorf("the meetup that had room holds %d speakers", len(reread.Speakers.V))
	}
}

func TestATouringSpeakerBringsTheirTalkIntoTheModal(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	organiser := tests.As(t, client, models.RoleModerator)
	stop, _ := programme(t, ctx, "Rust Hanoi")
	ferris := db.JSON[[]models.Speaker]{V: []models.Speaker{{Name: "Ferris", Topic: "Async Rust", Minutes: 40}}}
	if err := model.Update(ctx, &stop, db.Values{"speakers": ferris}); err != nil {
		t.Fatal(err)
	}
	modal := func(speakers ...map[string]any) *halogentest.FormState {
		return halogentest.ActionFormState("/admin/forge/meetups/bulk-actions/add-speakers-to-selected", map[string]any{"speakers": speakers})
	}

	modal(map[string]any{"name": "Corro"}, map[string]any{}).Set("speakers.1.name", "Ferris").Send(t, organiser).
		AssertSet("speakers.1.topic", "Async Rust").
		AssertSet("speakers.1.minutes", 40)
	modal(map[string]any{}).Set("speakers.0.name", "Nobody").Send(t, organiser).AssertNotSet("speakers.0.topic")
	// What the organiser wrote stays.
	modal(map[string]any{"topic": "Unsafe Rust"}).Set("speakers.0.name", "Ferris").Send(t, organiser).AssertNotSet("speakers.0.topic")
}
