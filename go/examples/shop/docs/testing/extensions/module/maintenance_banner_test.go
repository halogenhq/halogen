// Package module holds the tests of the maintenance banner as its own module
// runs them, with no application, of the Go edition's page "Test server
// extensions and stores" (docs/go/testing/extensions.md).
package module

//#region testing/extensions/3
import (
	"cmp"
	"context"
	"os"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	maintenancebanner "shop/docs/plugins/reference/banner"
)

// user is the tests' user, whom the panel lets in.
type user struct {
	ID int64
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// newApp returns an application with a panel that lists the banner, on
// SQLite in memory or on the database that DATABASE_URL names.
func newApp(t testing.TB, with ...laraveltest.Option) *laraveltest.Client {
	t.Helper()
	panel := halogen.NewPanel("admin", everyone).
		Renderer(react.New()).
		Plugins(maintenancebanner.New[user]())
	with = append([]laraveltest.Option{
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	}, with...)

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel},
	}, with...)
}

func TestTheBannersPanelOpens(t *testing.T) {
	newApp(t).ActingAs(&user{ID: 1}).Get("/admin").AssertOK()
}

func TestTheBannerReadsItsMessage(t *testing.T) {
	client := newApp(t, laraveltest.Env(map[string]string{"MAINTENANCE_BANNER_MESSAGE": "Back at 9:00."}))
	if message := laravel.ServicesOf[*maintenancebanner.Config](client.Context()).Message; message != "Back at 9:00." {
		t.Errorf("the banner reads %q", message)
	}
}

//#endregion testing/extensions/3
