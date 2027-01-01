package events

import (
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// stored puts a file on the public disk at a path that a field of directory gives one.
func stored(t *testing.T, client *laraveltest.Client, directory string) string {
	t.Helper()

	return put(t, client, directory+"/"+str.Random(40)+".png")
}

func put(t *testing.T, client *laraveltest.Client, path string) string {
	t.Helper()
	if err := client.Disk("public").Put(client.Context(), path, []byte("image")); err != nil {
		t.Fatal(err)
	}

	return path
}

func withPhotos(t *testing.T, client *laraveltest.Client, name string, photos ...string) models.Venue {
	t.Helper()
	place := models.Venue{Name: name, City: "Huế", Address: "1 Lê Lợi", CountryCode: "VN", Capacity: 80, Photos: db.NewJSON(photos)}
	if err := model.Create(client.Context(), &place); err != nil {
		t.Fatal(err)
	}

	return place
}

func TestADeletedVenueTakesThePhotosThatNoOneElseHolds(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	public := client.Disk("public")
	own, shared := stored(t, client, "venues"), stored(t, client, "venues")
	// Neither name is one that the field gives a file: the first is the host's, and the second another directory's.
	placed, elsewhere := put(t, client, "venues/placeholder.png"), stored(t, client, "speakers")
	loft := withPhotos(t, client, "Hue Loft", own, shared, placed, elsewhere)
	hall := withPhotos(t, client, "Hue Hall", shared)

	halogentest.CallAction(admin, "/admin/forge/venues/"+itoa(loft.ID), "delete", nil).AssertFound()
	public.AssertMissing(own).AssertExists(shared).AssertExists(placed).AssertExists(elsewhere)

	halogentest.CallAction(admin, "/admin/forge/venues/"+itoa(hall.ID), "delete", nil).AssertFound()
	public.AssertMissing(shared)
}

func TestAReplacedPhotoStaysWhileAnotherVenueHoldsIt(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	public := client.Disk("public")
	own, shared := stored(t, client, "venues"), stored(t, client, "venues")
	loft, hall := withPhotos(t, client, "Hue Loft", own, shared), withPhotos(t, client, "Hue Hall", shared)
	empty := func(place models.Venue) {
		t.Helper()
		admin.WithHeader("If-Match", "*").PatchJSON("/admin/forge/venues/"+itoa(place.ID), venue(place.Name, "Huế", map[string]any{"photos": []string{}})).AssertFound()
		if left := venueNamed(t, client, place.Name).Photos.V; len(left) > 0 {
			t.Fatalf("the save left %v", left)
		}
	}

	empty(loft)
	public.AssertMissing(own).AssertExists(shared)

	empty(hall)
	public.AssertMissing(shared)
}

func TestADeleteThatRollsBackLeavesThePhotos(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withRequestTransactions))
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	photo := stored(t, client, "venues")
	loft := withPhotos(t, client, "Hue Loft", photo)
	url := "/admin/forge/venues/" + itoa(loft.ID)

	halogentest.CallAction(admin.WithHeader("X-Take-Back", "1"), url, "delete", nil)
	venueNamed(t, client, "Hue Loft")
	client.Disk("public").AssertExists(photo)

	halogentest.CallAction(admin, url, "delete", nil).AssertFound()
	client.Disk("public").AssertMissing(photo)
}

// The manager's form has no file field, so its delete reads the files of the meetups' own form: the slides, the
// headshots in the speakers' items and the images of the description.
func TestAMeetupDeletedAtItsVenueTakesAllOfItsFiles(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	loft := room(t, client, "Hue Loft", 40)
	slides, headshot, image := stored(t, client, "slides"), stored(t, client, "speakers"), stored(t, client, "meetups")
	held := models.Meetup{
		Title: "Rust night", VenueID: &loft.ID, StartsAt: time.Now().Add(7 * 24 * time.Hour),
		Slides:   db.NewJSON([]string{slides}),
		Speakers: db.NewJSON([]models.Speaker{{Name: "Linh", Topic: "Async Rust", Minutes: 30, Headshot: &headshot}}),
		Description: new(db.NewJSON(map[string]any{
			"type": "doc", "content": []any{map[string]any{"type": "image", "attrs": map[string]any{"id": image, "src": "/storage/" + image}}},
		})),
	}
	if err := model.Create(ctx, &held); err != nil {
		t.Fatal(err)
	}

	halogentest.NewRelationManager("/admin/forge/venues/"+itoa(loft.ID), "meetups").
		CallAction(tests.As(t, client, models.RoleAdmin).WithoutRedirects(), held.ID, "delete", nil).AssertFound()
	if left, err := model.Query[models.Meetup]().WhereEq("id", held.ID).Exists(ctx); err != nil || left {
		t.Fatalf("the meetup is still there: %v", err)
	}
	client.Disk("public").AssertMissing(slides).AssertMissing(headshot).AssertMissing(image)
}

// withHalls adds /estate, whose venues a script and an AI client delete.
func withHalls(_ testing.TB, options *laravel.Options) {
	options.Packages = append(options.Packages, halogen.NewPanel("estate", policies.ViewPanel).
		Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(admin.AccessTokens).
		API(api.New()).
		MCP(mcp.New()).
		Resources(panels.NewResource[models.Venue]().
			Slug("halls").
			Policy(Policy[models.Venue]{
				ViewAny: policies.ViewAnyVenues,
				View:    policies.ViewVenue,
				Create:  policies.CreateVenue,
				Update:  policies.UpdateVenue,
				Delete:  policies.DeleteVenue,
			}).
			Form(func(v *models.Venue) *form.Form {
				return form.New(
					form.NewTextInput(&v.Name).Required(),
					form.NewFileUpload(&v.Photos).Disk("public").Directory("venues"),
				)
			}).
			Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
			RecordActions(action.NewDeleteAction()).
			API(func(*models.Venue) *api.Access { return api.NewReadAccess().Delete() }).
			AI(func(*models.Venue) *ai.Access { return ai.NewReadAccess().Delete() })))
}

func TestTheAPIAndAnAIClientTakeThePhotosToo(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withHalls))
	staff := tests.Staff(t, client.Context(), models.RoleAdmin)
	public := client.Disk("public")
	first, second := stored(t, client, "venues"), stored(t, client, "venues")
	loft, hall := withPhotos(t, client, "Hue Loft", first), withPhotos(t, client, "Hue Hall", second)

	halogentest.NewAPI(t, client, "estate", "/estate/api", staff).Scopes(ai.ScopeRead, ai.ScopeDelete).
		WithHeader("If-Match", "*").Delete("halls", loft.ID).AssertNoContent()
	public.AssertMissing(first)

	mcp := halogentest.NewMCP(t, client, "estate", "/estate/mcp", staff).Scopes(ai.ScopeRead, ai.ScopeDelete)
	asked := mcp.Tool("delete-record", map[string]any{"resource": "halls", "key": hall.ID})
	asked.AssertInputRequired()
	public.AssertExists(second)
	mcp.Accept(asked).AssertOK()
	public.AssertMissing(second)
}

func TestTheAPIAndAnAIClientAreToldThatMeetupsUseTheHall(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withHalls))
	staff := tests.Staff(t, client.Context(), models.RoleAdmin)
	hall := withPhotos(t, client, "Hue Hall")
	meetup := models.Meetup{Title: "Go Hue", VenueID: &hall.ID, StartsAt: time.Now()}
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}

	halogentest.NewAPI(t, client, "estate", "/estate/api", staff).Scopes(ai.ScopeRead, ai.ScopeDelete).
		WithHeader("If-Match", "*").Delete("halls", hall.ID).
		AssertStatus(409).AssertJSONPath("detail", "Other records use it. Change those first.")

	mcp := halogentest.NewMCP(t, client, "estate", "/estate/mcp", staff).Scopes(ai.ScopeRead, ai.ScopeDelete)
	mcp.Accept(mcp.Tool("delete-record", map[string]any{"resource": "halls", "key": hall.ID})).AssertToolError("refused")
	if _, err := model.Find[models.Venue](client.Context(), hall.ID); err != nil {
		t.Error(err)
	}
}

func TestAPhotoThatTheDiskKeepsIsNamedInTheActivityLog(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	gone := stored(t, client, "venues")
	// The disk deletes no directory as a file.
	stuck := "venues/" + str.Random(40) + ".png"
	put(t, client, stuck+"/in-the-way")
	loft := withPhotos(t, client, "Hue Loft", stuck, gone)
	browser := tests.As(t, client, models.RoleAdmin)

	halogentest.CallAction(browser.WithoutRedirects(), "/admin/forge/venues/"+itoa(loft.ID), "delete", nil).AssertFound()
	client.Disk("public").AssertMissing(gone)
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "venues", loft.ID, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "files_not_deleted" && len(e.Changes) == 1 && e.Changes[0].Field == "photos" && string(e.Changes[0].Old) == `["`+stuck+`"]`
	})
	browser.Get("/admin/forge/activity?filter%5Bevent%5D%5B%5D=files_not_deleted").AssertOK().
		AssertPropCount("records.data", 1).
		AssertProp("records.data.0.entry.kind", "deleted").
		AssertProp("records.data.0.entry.label", "Files weren't deleted").
		AssertProp("records.data.0.entry.changes.0.old", []any{stuck})
}
