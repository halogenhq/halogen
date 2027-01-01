// Package tests starts The Forge for its tests, on its seed, in a database
// of each test's own: PostgreSQL when DATABASE_URL names one, and SQLite in
// memory otherwise. It also gives the tests The Forge's title and its staff,
// and the browsers that act as them.
package tests

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	medialibrary "github.com/spatie/laravel-medialibrary-go"
	spatie "github.com/spatie/laravel-permission-go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"

	"demo/admin"
	"demo/bootstrap"
	"demo/database/seeders"
	"demo/models"
)

// A seeded copy of the database that an earlier run left decrypts in this one. The Rust Forge's tests use the same key.
const key = "base64:dGhlLWZvcmdlLWNvbmZvcm1hbmNlLWNhc2VzLWtleSE="

// Its public directory holds the asset module and the theme, wherever a test runs.
var root = func() string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Dir(filepath.Dir(file))
}()

// New returns a client of The Forge, seeded.
func New(t testing.TB, with ...laraveltest.Option) *laraveltest.Client {
	return NewOf(t, bootstrap.Options(), with...)
}

// NewOf returns a client of The Forge whose options are options, seeded, as
// a fixture that changes a panel of bootstrap.Options' builds it.
func NewOf(t testing.TB, options laravel.Options, with ...laraveltest.Option) *laraveltest.Client {
	env := map[string]string{
		"APP_BASE_PATH": root,
		"APP_NAME":      "The Forge",
		"APP_ENV":       "testing",
		"APP_URL":       "http://localhost",
		"APP_KEY":       key,
		// The roles of each title are its own, which Spatie's teams keep
		// apart.
		"PERMISSION_TEAMS": "true",
		// The seed opens a flag to a writer.
		"FEATURE_STORE": "database",
		// What the newsletter's provider signs its calls with.
		"WEBHOOK_CLIENT_SECRET": "newsletter-secret",
	}
	if os.Getenv("DATABASE_URL") == "" {
		env["DATABASE_URL"] = "sqlite::memory:"
	}
	with = append([]laraveltest.Option{
		laraveltest.Env(env),
		laraveltest.RefreshDatabase,
		laraveltest.SeedOnce("database"),
		laraveltest.FakeDisk("local", "public"),
	}, with...)

	client := laraveltest.New(t, withoutImageMagick(options), with...)
	// SeedOnce builds server databases before FakeDisk installs each test's library.
	ctx := client.Context()
	if err := errors.Join(seeders.Covers(ctx), seeders.ArticleImages(ctx), seeders.EventFiles(ctx), seeders.MeetupPhotos(ctx)); err != nil {
		t.Fatal(err)
	}
	return client
}

// Alter changes table for the rest of the test. MySQL and MariaDB commit the test's transaction as they change a table,
// so the test is skipped there.
func Alter(t testing.TB, ctx context.Context, table string, change func(*schema.Blueprint)) {
	t.Helper()
	if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		t.Skip("the database commits as it alters a table")
	}
	if err := schema.Alter(ctx, table, change); err != nil {
		t.Fatal(err)
	}
}

// Grant gives each persona's role abilities, by their names, that a fixture's
// panel checks and The Forge's own doesn't, such as a plugin's action. The
// seed's roles hold what The Forge's panel lists, and a server database seeds
// once for every test, so an ability that a fixture adds waits for its grant,
// as one that a release adds waits for the editor-in-chief's.
func Grant(t testing.TB, ctx context.Context, abilities ...string) {
	t.Helper()
	registrar := spatie.From(ctx)
	granted := make([]spatie.Ref, len(abilities))
	for i, name := range abilities {
		if _, err := registrar.FindOrCreatePermission(ctx, name, "admin"); err != nil {
			t.Fatal(err)
		}
		granted[i] = spatie.Name(name)
	}
	for _, role := range []models.Role{models.RoleAdmin, models.RoleEditor, models.RoleAuthor, models.RoleContributor, models.RoleModerator, models.RoleViewer} {
		if err := registrar.GivePermissionToRole(ctx, spatie.Name(string(role)), "admin", granted...); err != nil {
			t.Fatal(err)
		}
	}
}

// Granting returns a client of The Forge whose admin panel asks grant
// first about each of its checks, as a roles plugin's AuthorizeFunc does:
// a pointer to true allows the ability, to false denies it, and nil lets
// the ability decide.
func Granting(t testing.TB, grant func(user *models.User, ability halogen.PolicyAbility) *bool) *laraveltest.Client {
	options := bootstrap.Options()
	for _, pkg := range options.Packages {
		if panel, ok := pkg.(*halogen.Panel[models.User]); ok && panel.ID() == "admin" {
			panel.AuthorizeFunc(func(_ context.Context, user *models.User, ability halogen.PolicyAbility) (*bool, error) {
				return grant(user, ability), nil
			})
		}
	}

	return NewOf(t, options)
}

// withoutImageMagick returns options whose media library makes a photo's
// thumbnail a copy of the photo, since the machines that run the tests have
// no ImageMagick.
func withoutImageMagick(options laravel.Options) laravel.Options {
	options.Packages = slices.Clone(options.Packages)
	for i, pkg := range options.Packages {
		if _, ok := pkg.(*medialibrary.Package); ok {
			options.Packages[i] = admin.MediaLibrary(func(cfg *medialibrary.Config) { cfg.Processor = copies{} })
		}
	}
	return options
}

type copies struct{}

func (copies) Supports(m medialibrary.Media) bool { return strings.HasPrefix(m.MIMEType, "image/") }

func (copies) Convert(_ context.Context, photo []byte, _ medialibrary.Media, _ medialibrary.Conversion) ([]byte, medialibrary.ImageInfo, error) {
	return photo, medialibrary.ImageInfo{Width: 1, Height: 1}, nil
}

// Forge returns The Forge, the seed's first title.
func Forge(t testing.TB, ctx context.Context) models.Publication {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return forge
}

// Staff returns the seeded staff member who first took role, the persona
// that an HTTP case names.
func Staff(t testing.TB, ctx context.Context, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// As returns a browser of its own, with no cookies yet, that sends its
// requests as Staff's member of role, past their second factor.
func As(t testing.TB, client *laraveltest.Client, role models.Role) *webtest.Client {
	t.Helper()

	return conformance.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), string(role))
}

// AsUser returns a browser that sends its requests as user, past their
// second factor, and shares its cookies with client: pass
// client.NewBrowser() for a browser of its own.
func AsUser(client *laraveltest.Client, user *models.User) *webtest.Client {
	return client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, user)
	}).Client
}

// Hire returns a new staff member of role at The Forge, reached at email,
// with no posts. An editor or an admin, whom the panel asks for a second
// factor, signs in with a code by email.
func Hire(t testing.TB, ctx context.Context, role models.Role, email string) *models.User {
	t.Helper()
	user := models.User{
		Name: "Lan Pham", Email: email, Password: "unused", Role: role, Locale: "en",
		HasEmailAuthentication: role.CanEdit(), EmailVerifiedAt: new(time.Now()),
	}
	if err := model.Create(ctx, &user); err != nil {
		t.Fatal(err)
	}
	forge := Forge(t, ctx)
	if err := model.Attach(ctx, &forge, user); err != nil {
		t.Fatal(err)
	}

	return &user
}
