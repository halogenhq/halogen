package events

import (
	"reflect"
	"slices"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// adding is Add speakers' input of speakers, each as the modal sends them.
func adding(speakers ...map[string]any) map[string]any {
	return map[string]any{"speakers": speakers}
}

func TestARecordActionsItemsAreValidatedAndKeepOnlyTheirFields(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	meetup, _ := programme(t, ctx, "Rust Hanoi")
	minh := models.Speaker{Name: "Minh", Topic: "Rust", Minutes: 20}
	if err := model.Update(ctx, &meetup, db.Values{"speakers": db.NewJSON([]models.Speaker{minh})}); err != nil {
		t.Fatal(err)
	}

	// The second speaker has no name and talks too briefly.
	invalid := adding(map[string]any{"name": "Linh", "topic": "Rust", "minutes": 30}, map[string]any{"name": "", "topic": "Rust", "minutes": 1})
	if got := errorNames(t, halogentest.CallAction(moderator, meetupURL(meetup), "add-speakers", invalid)); !slices.Equal(got, []string{"speakers.1.minutes", "speakers.1.name"}) {
		t.Errorf("the invalid speakers fail %v", got)
	}
	if kept := client.Find[models.Meetup](meetup.ID); len(kept.Speakers.V) != 1 {
		t.Errorf("a refused run left %d speakers", len(kept.Speakers.V))
	}

	// An email and a keynote, which the modal's item form doesn't hold.
	linh := map[string]any{"name": "Linh", "topic": "Rust", "minutes": 30, "email": "linh@example.com", "keynote": true}
	halogentest.CallAction(moderator.WithoutRedirects(), meetupURL(meetup), "add-speakers", adding(linh)).AssertFound()
	halogentest.AssertNotified(t, moderator.Get("/admin/forge/meetups").AssertOK(), schema.StatusSuccess, "Đã thêm diễn giả.")
	want := []models.Speaker{minh, {Name: "Linh", Topic: "Rust", Minutes: 30}}
	if got := client.Find[models.Meetup](meetup.ID).Speakers.V; !reflect.DeepEqual(got, want) {
		t.Errorf("the lineup is %+v, not %+v", got, want)
	}
}

func TestOnlyTheCommunityTeamAddsSpeakers(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	meetup, _ := programme(t, ctx, "Rust Hanoi")
	key := itoa(meetup.ID)

	// A list of speakers is costly to type again, so a stray click beside
	// the slide-over leaves it open.
	moderator := tests.As(t, client, models.RoleModerator)
	list := moderator.Get("/admin/forge/meetups?per_page=100").AssertOK().
		AssertProp("resource.table.recordActions.0.name", "add-speakers").
		AssertProp("resource.table.recordActions.0.slideOver", true).
		AssertProp("resource.table.recordActions.0.withoutClosingByClickingAway", true)
	halogentest.ReadList(t, list).AssertRecordActionVisible(key, "add-speakers")

	viewer := tests.As(t, client, models.RoleViewer)
	halogentest.ReadList(t, viewer.Get("/admin/forge/meetups?per_page=100").AssertOK()).AssertRecordActionHidden(key, "add-speakers")
	// The row doesn't offer it, so a forced run is forbidden.
	ferris := map[string]any{"name": "Ferris", "topic": "Rust", "minutes": 30}
	halogentest.CallAction(viewer, meetupURL(meetup), "add-speakers", adding(ferris)).AssertForbidden()
	if kept := client.Find[models.Meetup](meetup.ID); len(kept.Speakers.V) != 0 {
		t.Errorf("a forbidden run added %+v", kept.Speakers.V)
	}
}
