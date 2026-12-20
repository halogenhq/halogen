package events

import (
	"net/http"
	"slices"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"demo/models"
	"demo/tests"
)

func TestTheApplicationsCodeReachesAMeetupsAgendaUnderTheMeetup(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	meetup, err := model.Query[models.Meetup]().WhereEq("title", "WebAssembly beyond the browser").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor, forge := tests.Staff(t, ctx, models.RoleEditor), tests.Forge(t, ctx)
	admin, err := halogen.For[models.User]().Panel(ctx, "admin")
	if err != nil {
		t.Fatal(err)
	}
	if ctx, err = admin.InTenant(ctx, &forge); err != nil {
		t.Fatal(err)
	}

	agenda, err := admin.Records(ctx, editor, "meetups/"+itoa(meetup.ID)+"/agenda-items")
	if err != nil {
		t.Fatal(err)
	}
	slot, err := agenda.Create(ctx, map[string]any{"title": "Questions from the floor", "starts_at": "21:00", "minutes": 15})
	if err != nil {
		t.Fatal(err)
	}
	listed, err := agenda.List(ctx, halogen.ListQuery{})
	if err != nil {
		t.Fatal(err)
	}
	stored, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	created := slices.ContainsFunc(listed.Records, func(listed halogen.ListedRecord) bool { return listed.Key == slot.Key })
	if len(listed.Records) != stored || !created {
		t.Errorf("the agenda lists %+v, of %d slots", listed.Records, stored)
	}

	for _, path := range []string{"agenda-items", "meetups/0/agenda-items", "meetups/" + itoa(meetup.ID) + "/venues", "nothing"} {
		if _, err := admin.Records(ctx, editor, path); web.StatusOf(err) != http.StatusNotFound {
			t.Errorf("the records at %s answer %v", path, err)
		}
	}
}
