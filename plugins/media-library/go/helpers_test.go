package medialibrary_test

import (
	"cmp"
	"context"
	"net/http"
	"net/url"
	"os"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
)

// The application of the module's tests: a meetup whose photos and scans are
// media collections, in a panel with the plugin, on SQLite in memory or on
// the database that DATABASE_URL names. Each test's disks are directories of
// its own.

// meetup is a meetup, whose photos and scans are media.
type meetup struct {
	ID     int64                    `json:"id"`
	Title  string                   `json:"title"`
	Photos []medialibrary.MediaItem `json:"photos" db:"-"`
	Scans  []medialibrary.MediaItem `json:"scans" db:"-"`
}

// talk is a talk of a meetup, which its form chooses from the meetups' table
// or creates.
type talk struct {
	ID       int64   `json:"id"`
	Title    string  `json:"title"`
	MeetupID int64   `json:"meetup_id"`
	Meetup   *meetup `json:"meetup,omitzero" model:"belongs_to"`
}

func createMeetups(ctx context.Context) error {
	if err := schema.Create(ctx, "meetups", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
	}); err != nil {
		return err
	}

	return schema.Create(ctx, "talks", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
		table.ForeignID("meetup_id").Constrained()
	})
}

// user is a member of the staff. Ada manages the media library, Bao sees it
// alone, Cam changes no meetup and reads no secret one, and Dan changes
// meetups without seeing the media library.
type user struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }
func (u user) CanViewMedia() bool      { return u.ID != dan.ID }
func (u user) CanManageMedia() bool    { return u.ID == ada.ID }

var (
	ada = user{ID: 1, Name: "Ada"}
	bao = user{ID: 2, Name: "Bao"}
	cam = user{ID: 3, Name: "Cam"}
	dan = user{ID: 4, Name: "Dan"}
)

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func nobody() auth.Ability[user] {
	return func(context.Context, *user) error { return auth.Deny("Nobody deletes a meetup.") }
}

// The meetup's photos, at most three of 64 KB, on the public disk, with a thumbnail
// that the conversion makes before the save goes on.
func photosCollection() spatie.Collection {
	return spatie.Collection{
		Name:             "photos",
		AcceptsMIMETypes: []string{"image/png", "image/jpeg"},
		Conversions: func(spatie.Media) []spatie.Conversion {
			return []spatie.Conversion{{Name: "thumb", Width: 8, NonOptimized: true, Queued: new(false)}}
		},
	}
}

// The meetup's scans, on a private disk that signs no URL.
func scansCollection() spatie.Collection {
	return spatie.Collection{Name: "scans", Disk: "private"}
}

func photos() *medialibrary.MediaCollection[meetup] {
	return medialibrary.NewMediaCollection[meetup](photosCollection()).Preview("thumb").MaxFiles(3).MaxSize(64).Reorderable().ImageEditor().ExistingMedia()
}

func scans() *medialibrary.MediaCollection[meetup] {
	return medialibrary.NewMediaCollection[meetup](scansCollection())
}

// copies makes a conversion of the original's own bytes, since the tests
// have no ImageMagick.
type copies struct{}

func (copies) Supports(m spatie.Media) bool { return m.MIMEType == "image/png" }

func (copies) Convert(_ context.Context, data []byte, _ spatie.Media, _ spatie.Conversion) ([]byte, spatie.ImageInfo, error) {
	return data, spatie.ImageInfo{Width: 1, Height: 1}, nil
}

// library is Spatie's package as the application lists it, which the
// plugin's own gives way to.
func library() *spatie.Package {
	return spatie.New(func(cfg *spatie.Config) {
		cfg.Processor = copies{}
		cfg.Profiles["meetup"] = spatie.StaticProfile{MediaCollections: []spatie.Collection{photosCollection(), scansCollection()}}
	})
}

func meetups() *halogen.Resource[meetup, user] {
	return halogen.For[user]().NewResource[meetup]().
		Policy(halogen.Policy[meetup, user]{
			ViewAny: everyone,
			Create:  everyone,
			View: func(m *meetup) auth.Ability[user] {
				return func(_ context.Context, u *user) error {
					if u.ID == cam.ID && strings.HasPrefix(m.Title, "Secret") {
						return auth.Deny("Cam reads no secret meetup.")
					}
					return nil
				}
			},
			Update: func(*meetup) auth.Ability[user] {
				return func(_ context.Context, u *user) error {
					if u.ID == cam.ID {
						return auth.Deny("Cam changes no meetup.")
					}
					return nil
				}
			},
			Delete: func(*meetup) auth.Ability[user] { return nobody() },
		}).
		RecordTitleAttribute(func(m *meetup) *string { return &m.Title }).
		Form(func(m *meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required(),
				medialibrary.NewMediaUpload(&m.Photos, photos()).Label("Gallery"),
				medialibrary.NewMediaUpload(&m.Scans, scans()),
			)
		}).
		Table(func(m *meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title),
				table.NewRelatedImageColumn("photos", photos()),
			)
		}).
		Infolist(func(m *meetup) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&m.Title), entries.NewRelatedImageEntry(&m.Photos))
		}).
		RecordActions(action.NewReplicateAction()).
		// It runs once the media have written their files, which the
		// refusal's rollback removes.
		AfterSave(func(_ context.Context, m *meetup) error {
			if m.Title == refused {
				return web.Errorf(http.StatusConflict, "Refused.")
			}
			return nil
		})
}

func talks() *halogen.Resource[talk, user] {
	return halogen.For[user]().NewResource[talk]().
		Policy(halogen.Policy[talk, user]{
			ViewAny: everyone,
			Create:  everyone,
			Update:  func(*talk) auth.Ability[user] { return everyone() },
			Delete:  func(*talk) auth.Ability[user] { return nobody() },
		}).
		RecordTitleAttribute(func(t *talk) *string { return &t.Title }).
		Form(func(t *talk) *form.Form {
			return form.New(
				form.NewTextInput(&t.Title).Required(),
				form.NewSelect(&t.MeetupID).Relationship(&t.Meetup, &t.Meetup.Title).Required().TableSelect().CreateOptionForm(),
			)
		}).
		Table(func(t *talk) *table.Table { return table.New(table.NewTextColumn(&t.Title)) })
}

// refused is the title of a meetup whose save its resource refuses.
const refused = "Refused"

func panel(plugin *medialibrary.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).
		Renderer(react.New()).
		Plugins(plugin).
		Resources(meetups())
}

var database = laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")})

// newApp returns an application with the panel and Spatie's package, with
// the meetups' and the albums' tables.
func newApp(t *testing.T, plugin *medialibrary.Plugin[user], with ...laraveltest.Option) *laraveltest.Client {
	t.Helper()
	private := t.TempDir()

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{library(), panel(plugin)},
		// RefreshDatabase migrates once for the whole package, so each application has every table.
		Migrations: []db.Migration{
			{Name: "2026_12_17_000001_create_meetups_table", Run: createMeetups},
			{Name: "2027_01_01_000001_create_albums_table", Run: createAlbums},
		},
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.Filesystems.Disks["private"] = config.LocalDisk{Root: private}
		},
	}, append([]laraveltest.Option{database, laraveltest.RefreshDatabase, laraveltest.FakeDisk("local", "public")}, with...)...)
}

// browser returns a browser of its own that sends its requests as u, once a
// page has started its session, which the uploads belong to.
func browser(client *laraveltest.Client, u *user) *webtest.Client {
	b := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, u) })
	b.Get("/admin/meetups").AssertOK()

	return b
}

// writer returns b as it sends a form's JSON, which a failed write answers
// with its errors.
func writer(b *webtest.Client) *webtest.Client {
	return b.WithHeader("Accept", "application/json").WithoutRedirects()
}

// uploads uploads an image of each of names for field of the create form,
// or of the edit form of the meetup whose key is record, and returns the
// field's items of them.
func uploads(t *testing.T, b *webtest.Client, field string, record int64, names ...string) []any {
	t.Helper()
	values := url.Values{"resource": {"meetups"}, "field": {field}}
	if record != 0 {
		values.Set("record", strconv.FormatInt(record, 10))
	}
	items := make([]any, len(names))
	for at, name := range names {
		response := b.WithHeader("Accept", "application/json").
			Upload("/admin/uploads?"+values.Encode(), nil, webtest.FakeImage("file", name, 32, 24)).
			AssertOK()
		items[at] = map[string]any{"upload": response.JSON[map[string]string]()["token"], "name": name}
	}

	return items
}

func newMeetup(t *testing.T, client *laraveltest.Client, title string) meetup {
	t.Helper()
	m := meetup{Title: title}
	if err := model.Create(client.Context(), &m); err != nil {
		t.Fatal(err)
	}

	return m
}

func latestMeetup(t *testing.T, client *laraveltest.Client) meetup {
	t.Helper()
	m, err := model.Query[meetup]().OrderByDesc("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return m
}

func createWithPhotos(t *testing.T, client *laraveltest.Client, b *webtest.Client, names ...string) meetup {
	t.Helper()
	items := uploads(t, b, "photos", 0, names...)
	writer(b).PostJSON("/admin/meetups", map[string]any{"title": "Rust meetup", "photos": items, "scans": []any{}}).AssertFound()

	return latestMeetup(t, client)
}

func media(t *testing.T, client *laraveltest.Client, m meetup, collection string) []spatie.Media {
	t.Helper()
	owner, err := spatie.OwnerOf(&m)
	if err != nil {
		t.Fatal(err)
	}
	found, err := spatie.From(client.Context()).GetMedia(client.Context(), owner, collection)
	if err != nil {
		t.Fatal(err)
	}

	return found
}

// kept returns the item of a kept media, as the field sends it back.
func kept(m spatie.Media) map[string]any {
	return map[string]any{"uuid": m.UUID, "name": m.Name}
}

func record(m meetup) string {
	return "/admin/meetups/" + strconv.FormatInt(m.ID, 10)
}
