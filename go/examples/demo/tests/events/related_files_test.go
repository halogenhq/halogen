package events

import (
	"context"
	"encoding/json/v2"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A private file of a related record shows to a user whom that record's own policy lets view it. The Forge shows no
// such file, so the resources and the policy are these tests'.
func TestAPrivateFileOfARelatedRecordShowsToWhomItsOwnPolicyLetsViewIt(t *testing.T) {
	asked := map[int64]int{}
	view := ability.NewRecord("KitPolicy", "view", func(_ context.Context, user *models.User, meetup *models.Meetup) error {
		asked[meetup.ID]++
		return auth.Allow(user.Role != models.RoleViewer || strings.HasPrefix(meetup.Title, "Open"))
	})
	viewHall := ability.NewRecord("HallPolicy", "view", func(_ context.Context, user *models.User, hall *models.Venue) error {
		return auth.Allow(user.Role != models.RoleViewer || !strings.HasPrefix(hall.Name, "Closed"))
	})
	update := ability.NewRecord("HallPolicy", "update", func(context.Context, *models.User, *models.Venue) error { return nil })
	halls := func(slug string) *halogen.Resource[models.Venue, models.User] {
		return panels.NewResource[models.Venue]().Slug(slug).
			Policy(Policy[models.Venue]{Owner: "HallPolicy", ViewAny: policies.ViewAnyVenues, View: viewHall, Create: policies.CreateVenue, Update: update, Delete: policies.DeleteVenue}).
			Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
			WithoutCreatePage()
	}
	client := feed(t,
		panels.NewResource[models.Meetup]().Slug("press-kits").
			Policy(Policy[models.Meetup]{ViewAny: policies.ViewAnyMeetups, View: view, Create: policies.CreateMeetup, Update: updatePress, Delete: policies.DeleteMeetup}).
			WithoutCreatePage().
			Form(func(m *models.Meetup) *form.Form {
				return form.New(form.NewTextInput(&m.Title).Required(), form.NewGroup().Relationship(&m.Venue, func(v *models.Venue) []form.Component {
					return []form.Component{form.NewTextInput(&v.Name), form.NewFileUpload(&v.Photos).Disk("local")}
				}))
			}).
			Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }),
		halls("halls").
			Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name).Required()) }).
			Infolist(func(v *models.Venue) *entries.Infolist {
				return entries.New(entries.NewRelationshipRepeatableEntry(&v.Meetups).Schema(func(m *models.Meetup) []form.Component {
					return []form.Component{
						entries.NewTextEntry(&m.Title),
						entries.NewImageEntry(&m.CancellationReason).Alt("Contract").Disk("local"),
						entries.NewImageEntry(&m.StreamURL).Alt("Seat plan").Disk("local"),
					}
				}))
			}),
		halls("hall-forms").
			Form(func(v *models.Venue) *form.Form {
				return form.New(form.NewTextInput(&v.Name).Required(), form.NewHasManyRepeater(&v.Meetups).Schema(func(m *models.Meetup) []form.Component {
					return []form.Component{
						form.NewTextInput(&m.Title),
						form.NewFileUpload(&m.CancellationReason).Disk("local"),
						form.NewFileUpload(&m.StreamURL).Disk("local"),
					}
				}))
			}),
	)
	hall := &models.Venue{Name: "Town Hall", City: "Hanoi", CountryCode: "VN"}
	if err := model.Create(client.Context(), hall); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"open", "closed"} {
		title := map[string]string{"open": "Open stage", "closed": "Closed rehearsal"}[name]
		if err := model.Create(client.Context(), &models.Meetup{
			Title: title, StartsAt: time.Now().Add(time.Hour), VenueID: &hall.ID,
			CancellationReason: new("press/" + name + ".png"), StreamURL: new("press/" + name + "-plan.png"),
		}); err != nil {
			t.Fatal(err)
		}
	}

	closed := &models.Venue{Name: "Closed Hall", City: "Hanoi", CountryCode: "VN", Photos: db.NewJSON([]string{"halls/closed.png"})}
	if err := model.Create(client.Context(), closed); err != nil {
		t.Fatal(err)
	}
	away := &models.Meetup{Title: "Open day", StartsAt: time.Now().Add(time.Hour), VenueID: &closed.ID}
	if err := model.Create(client.Context(), away); err != nil {
		t.Fatal(err)
	}

	for role, shown := range map[models.Role][]string{
		models.RoleEditor: {"press/closed-plan.png", "press/closed.png", "press/open-plan.png", "press/open.png"},
		models.RoleViewer: {"press/open-plan.png", "press/open.png"},
	} {
		browser := tests.As(t, client, role)
		once := func(place string) {
			for id, times := range asked {
				if times > 1 {
					t.Errorf("the %s's %s asks the policy of meetup %d %d times", role, place, id, times)
				}
			}
			clear(asked)
		}

		infolist, err := json.Marshal(browser.Get("/feed/halls/" + itoa(hall.ID) + "/record-view").AssertOK().JSON[schema.RecordView]().Record["meetups"])
		if err != nil {
			t.Fatal(err)
		}
		once("infolist")
		for _, path := range []string{"press/closed-plan.png", "press/closed.png", "press/open-plan.png", "press/open.png"} {
			if strings.Contains(string(infolist), path) != slices.Contains(shown, path) {
				t.Errorf("the %s's infolist and %s: %s", role, path, infolist)
			}
		}
		if text := string(infolist); !strings.Contains(text, "Open stage") || !strings.Contains(text, "Closed rehearsal") {
			t.Errorf("the %s's infolist lacks a title: %s", role, text)
		}

		form := "/feed/hall-forms/" + itoa(hall.ID)
		for place, urls := range map[string]schema.FileURLs{
			"View page": browser.Get(form).AssertOK().Prop[schema.FileURLs]("fileUrls"),
			"Edit page": browser.Get(form + "/edit").AssertOK().Prop[schema.FileURLs]("fileUrls"),
		} {
			var paths []string
			for _, files := range urls {
				for path := range files {
					paths = append(paths, path)
				}
			}
			slices.Sort(paths)
			if !slices.Equal(paths, shown) {
				t.Errorf("the %s's %s shows %v, not %v", role, place, paths, shown)
			}
		}
		kit := browser.Get("/feed/press-kits/" + itoa(away.ID) + "/edit").AssertOK().Prop[schema.FileURLs]("fileUrls")
		if held := len(kit["venue.photos"]); held != map[models.Role]int{models.RoleEditor: 1}[role] {
			t.Errorf("the %s's layout shows %d files of the hall: %v", role, held, kit)
		}
		clear(asked)
	}
}
