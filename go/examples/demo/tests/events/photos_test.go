package events

import (
	"context"
	"errors"
	"net/http"
	"net/url"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/storage"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

var panels = halogen.For[models.User]()

type Policy[M any] = halogen.Policy[M, models.User]

var (
	errIndexDown = errors.New("the search index is down")
	errTakenBack = errors.New("the request takes back what it wrote")
)

func indexDown[E any](context.Context, E) error { return errIndexDown }

func withListenersThatFail(_ testing.TB, options *laravel.Options) {
	options.Listeners = append(options.Listeners,
		laravel.Listen(indexDown[halogen.RecordCreated]),
		laravel.Listen(indexDown[halogen.RecordUpdated]),
		laravel.Listen(indexDown[halogen.ActionRan]),
	)
}

// A panel that takes no transaction for its writes, as the magazine's two do.
func withGallery(_ testing.TB, options *laravel.Options) {
	options.Packages = append(options.Packages, halogen.NewPanel("gallery", policies.ViewPanel).
		Renderer(react.New()).
		Resources(panels.NewResource[models.Venue]().
			Slug("halls").
			Policy(Policy[models.Venue]{
				ViewAny: policies.ViewAnyVenues,
				View:    policies.ViewVenue,
				Create:  policies.CreateVenue,
				Update:  policies.UpdateVenue,
				Delete:  policies.DeleteVenue,
			}).
			AfterSave(func(_ context.Context, v *models.Venue) error {
				if v.Name == "Refused" {
					return web.Errorf(http.StatusConflict, "Refused.")
				}
				return nil
			}).
			Form(func(v *models.Venue) *form.Form {
				return form.New(
					form.NewTextInput(&v.Name).Required(),
					form.NewTextInput(&v.Capacity).Required(),
					form.NewTextInput(&v.Address).Required(),
					form.NewTextInput(&v.City).Required(),
					form.NewTextInput(&v.CountryCode).Required(),
					form.NewFileUpload(&v.Photos).Image().Disk("public").Directory("venues"),
				)
			}).
			Table(func(v *models.Venue) *table.Table {
				return table.New(table.NewTextColumn(&v.Name))
			}).
			RecordActions(action.NewEditAction())))
}

// A host's middleware that runs each request in a transaction, which rolls back when the request asks it to.
func withRequestTransactions(_ testing.TB, options *laravel.Options) {
	configured := options.Middleware
	options.Middleware = func(m *laravel.Middleware, cfg *config.Config) {
		configured(m, cfg)
		m.Global.Append(web.MiddlewareFunc(func(r *web.Request, next web.Next) *web.Response {
			var response *web.Response
			err := db.Transaction(r, func(ctx context.Context) error {
				response = next(r.WithContext(ctx))
				if r.Header.Get("X-Take-Back") != "" {
					return errTakenBack
				}
				return nil
			})
			if err != nil && !errors.Is(err, errTakenBack) {
				return web.Fail(err)
			}
			return response
		}))
	}
}

func uploadPhoto(browser *webtest.Client, panel, resource string) string {
	return token(browser.WithHeader("Accept", "application/json").
		Upload(panel+"/uploads?"+url.Values{"resource": {resource}, "field": {"photos"}}.Encode(), nil, webtest.FakeImage("file", "hall.png", 64, 48)))
}

func filesOf(t *testing.T, ctx context.Context, disk, directory string) []string {
	t.Helper()
	var paths []string
	for path, err := range storage.Use(disk).AllFiles(ctx, directory) {
		if err != nil {
			t.Fatal(err)
		}
		paths = append(paths, path)
	}

	return slices.Sorted(slices.Values(paths))
}

func TestAVenueWhoseListenerFailsIsSavedWithItsPhotos(t *testing.T) {
	for _, in := range []struct{ panel, resource string }{{"/admin/forge", "venues"}, {"/gallery", "halls"}} {
		t.Run(in.resource, func(t *testing.T) {
			client := tests.New(t, laraveltest.OptionFunc(withListenersThatFail), laraveltest.OptionFunc(withGallery))
			ctx := client.Context()
			// The admin reads the panel in English.
			admin := tests.As(t, client, models.RoleAdmin)
			saved := func(page *webtest.Response, toast string) models.Venue {
				t.Helper()
				halogentest.AssertNotified(t, page.AssertOK().AssertReported(errIndexDown), schema.StatusSuccess, toast)
				hall := venueNamed(t, client, "Hue Hall")
				if len(hall.Photos.V) != 1 || !strings.HasPrefix(hall.Photos.V[0], "venues/") {
					t.Fatalf("the venue's photos are %v", hall.Photos.V)
				}
				client.Disk("public").AssertExists(hall.Photos.V[0])
				if left := filesOf(t, ctx, "local", "halogen-tmp"); len(left) > 0 {
					t.Errorf("the save left its upload waiting: %v", left)
				}
				return hall
			}
			venues := in.panel + "/" + in.resource

			first := uploadPhoto(admin, in.panel, in.resource)
			created := saved(admin.PostJSON(venues, venue("Hue Hall", "Huế", map[string]any{"photos": []string{first}})), "Venue created")

			second := uploadPhoto(admin, in.panel, in.resource)
			updated := saved(admin.WithHeader("If-Match", "*").PatchJSON(venues+"/"+itoa(created.ID), venue("Hue Hall", "Huế", map[string]any{"photos": []string{second}})), "Venue saved")
			if updated.Photos.V[0] == created.Photos.V[0] {
				t.Errorf("the venue kept the photo %v", created.Photos.V)
			}
			client.Disk("public").AssertMissing(created.Photos.V[0])
		})
	}
}

func TestAVenuesPhotosEndAsTheTransactionAroundItsSaveDoes(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withRequestTransactions))
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	before := filesOf(t, ctx, "public", "venues")
	photo := uploadPhoto(admin, "/admin/forge", "venues")
	hall := venue("Hue Hall", "Huế", map[string]any{"photos": []string{photo}})

	admin.WithHeader("X-Take-Back", "1").PostJSON("/admin/forge/venues", hall).AssertFound()

	client.AssertDatabaseMissing("venues", map[string]any{"name": "Hue Hall"})
	if after := filesOf(t, ctx, "public", "venues"); !slices.Equal(after, before) {
		t.Errorf("the venue that rolled back left the photos %v beside %v", after, before)
	}
	if waits := filesOf(t, ctx, "local", "halogen-tmp"); len(waits) != 1 {
		t.Fatalf("the upload waits as %v, not as one file", waits)
	}

	// The upload waited for another try.
	admin.PostJSON("/admin/forge/venues", hall).AssertFound()
	client.Disk("public").AssertExists(venueNamed(t, client, "Hue Hall").Photos.V[0])
	if left := filesOf(t, ctx, "local", "halogen-tmp"); len(left) > 0 {
		t.Errorf("the save left its upload waiting: %v", left)
	}
}

// The files' paths and the record commit together, so the form takes a transaction where the panel takes none, which
// rolls back alone inside a host's that commits.
func TestASaveWithPhotosThatAHookRefusesKeepsTheRecordAndItsPhotos(t *testing.T) {
	for name, options := range map[string][]laraveltest.Option{
		"alone":                 {laraveltest.OptionFunc(withGallery)},
		"in a host's that ends": {laraveltest.OptionFunc(withGallery), laraveltest.OptionFunc(withRequestTransactions)},
	} {
		t.Run(name, func(t *testing.T) {
			client := tests.New(t, options...)
			ctx := client.Context()
			admin := tests.As(t, client, models.RoleAdmin)
			loft := venueNamed(t, client, "The Forge Loft")
			before := filesOf(t, ctx, "public", "venues")
			photo := uploadPhoto(admin, "/gallery", "halls")

			hall := "/gallery/halls/" + itoa(loft.ID)
			refused := admin.From(hall+"/edit").
				WithHeader("If-Match", "*").PatchJSON(hall, venue("Refused", "Hanoi", map[string]any{"photos": []string{photo}})).
				AssertOK()
			halogentest.AssertNotified(t, refused, schema.StatusDanger, "Refused.")

			if saved := client.Find[models.Venue](loft.ID); saved.Name != loft.Name || !slices.Equal(saved.Photos.V, loft.Photos.V) {
				t.Errorf("the refused save left %s with %v", saved.Name, saved.Photos.V)
			}
			if after := filesOf(t, ctx, "public", "venues"); !slices.Equal(after, before) {
				t.Errorf("the refused save left the photos %v of %v", after, before)
			}
			if waits := filesOf(t, ctx, "local", "halogen-tmp"); len(waits) != 1 {
				t.Errorf("the upload waits as %v, not as one file", waits)
			}
		})
	}
}

func TestSlidesWhoseActionsListenerFailsStayWithTheirMeetup(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withListenersThatFail))
	admin := tests.As(t, client, models.RoleAdmin)
	rust := night(t, client, "Rust night", map[string]string{})
	slides := token(uploadFor(admin, rust, "upload-slides", "slides", deck("Async Rust.pdf")))

	page := halogentest.CallAction(admin.From("/admin/forge/meetups"), "/admin/forge/meetups/"+itoa(rust.ID), "upload-slides", map[string]any{"slides": []string{slides}}).
		AssertOK().
		AssertReported(errIndexDown)

	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Slides uploaded")
	saved := client.Find[models.Meetup](rust.ID)
	if len(saved.Slides.V) != 1 {
		t.Fatalf("the meetup holds the decks %v", saved.Slides.V)
	}
	client.Disk("public").AssertExists(saved.Slides.V[0])
	if left := filesOf(t, client.Context(), "local", "halogen-tmp"); len(left) > 0 {
		t.Errorf("the run left its upload waiting: %v", left)
	}
}
