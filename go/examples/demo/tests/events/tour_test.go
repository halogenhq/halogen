package events

import (
	"strconv"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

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
	keys := []string{strconv.FormatInt(open.ID, 10), strconv.FormatInt(full.ID, 10)}
	tour := map[string]any{"speakers": []map[string]any{
		{"name": "Ferris", "topic": "Async Rust", "minutes": 30},
		{"name": "Corro", "topic": "Unsafe Rust", "minutes": 30},
	}}

	halogentest.CallBulkAction(organiser.WithoutRedirects(), "/admin/forge/meetups", "add-speakers-to-selected", keys, tour).AssertFound()
	page := organiser.Get("/admin/forge/meetups").AssertOK()
	failed := halogentest.AssertOutcome(t, page, keys[1], schema.OutcomeFailed)
	if failed.Reason == nil || *failed.Reason != full.Title+"'s lineup is full" {
		t.Errorf("the full meetup failed for %v", failed.Reason)
	}
	halogentest.AssertOutcome(t, page, keys[0], schema.OutcomeNotAttempted)
	reread, err := model.Find[models.Meetup](ctx, open.ID)
	if err != nil {
		t.Fatal(err)
	}
	if len(reread.Speakers.V) != before {
		t.Errorf("the open meetup has %d speakers after a run that rolled back, not %d", len(reread.Speakers.V), before)
	}

	one := map[string]any{"speakers": []map[string]any{{"name": "Ferris", "topic": "Async Rust", "minutes": 30}}}
	halogentest.CallBulkAction(organiser.WithoutRedirects(), "/admin/forge/meetups", "add-speakers-to-selected", keys, one).AssertFound()
	page = organiser.Get("/admin/forge/meetups").AssertOK()
	halogentest.AssertOutcome(t, page, keys[0], schema.OutcomeSucceeded)
	halogentest.AssertOutcome(t, page, keys[1], schema.OutcomeSucceeded)
	if reread, _ = model.Find[models.Meetup](ctx, full.ID); len(reread.Speakers.V) != 8 {
		t.Errorf("the meetup that had room holds %d speakers", len(reread.Speakers.V))
	}
}
