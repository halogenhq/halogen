package events

import (
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAMeetupIsDuplicatedAsNextMonthsThroughItsForm(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	startsAt := time.Date(2027, time.March, 4, 11, 0, 0, 0, time.UTC)
	endsAt := startsAt.Add(2 * time.Hour)
	march := models.Meetup{Title: "Rust Hanoi monthly", StartsAt: startsAt, EndsAt: &endsAt, Slides: db.JSON[[]string]{V: []string{"slides/march.pdf"}}}
	if err := model.Create(ctx, &march); err != nil {
		t.Fatal(err)
	}
	key := strconv.FormatInt(march.ID, 10)
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	moderator := actAs(client.Client.NewBrowser(), "moderator")

	list := moderator.Get("/admin/forge/meetups?per_page=100").AssertOK()
	halogentest.AssertRecordActionVisible(t, list, key, "replicate")
	halogentest.AssertActionHasLabel(t, list, "replicate", "Duplicate as next month's meetup")

	halogentest.CallAction(moderator.WithoutRedirects(), "/admin/forge/meetups/"+key, "replicate", nil).AssertFound()
	april, err := model.Query[models.Meetup]().WhereEq("title", "Rust Hanoi monthly").Where("id", "!=", march.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if !april.StartsAt.Equal(startsAt.AddDate(0, 1, 0)) || april.EndsAt == nil || !april.EndsAt.Equal(endsAt.AddDate(0, 1, 0)) || len(april.Slides.V) != 0 {
		t.Errorf("the copy is %+v", april)
	}
	if kept, _ := model.Find[models.Meetup](ctx, march.ID); len(kept.Slides.V) != 1 {
		t.Errorf("this month's slides moved: %v", kept.Slides.V)
	}

	// The policy's create decides: a viewer, who creates no meetup, isn't
	// offered a copy.
	viewer := actAs(client.Client.NewBrowser(), "viewer")
	halogentest.AssertRecordActionHidden(t, viewer.Get("/admin/forge/meetups?per_page=100").AssertOK(), key, "replicate")
	halogentest.CallAction(viewer, "/admin/forge/meetups/"+key, "replicate", nil).AssertForbidden()
}
