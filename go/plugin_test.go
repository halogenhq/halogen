package example_test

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
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	example "github.com/halogenhq/halogen-media-library/go"
)

// user is the tests' user, whom the panel lets in.
type user struct {
	ID int64
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

// everyone lets every user into the panel.
func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// panel returns a panel with the plugin, on the renderer that the plugin's
// tests check it on.
func panel() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).
		Renderer(react.New()).
		Plugins(example.New[user]())
}

// newApp returns an application with the panel, on SQLite in memory or on
// the database that DATABASE_URL names, with the plugin's tables.
func newApp(t testing.TB, with ...laraveltest.Option) *laraveltest.Client {
	t.Helper()
	with = append([]laraveltest.Option{
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	}, with...)

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel()},
	}, with...)
}

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, panel(), "example", os.DirFS("resources/js/halogen"))
}

func TestThePanelServesThePluginsModule(t *testing.T) {
	newApp(t).Get("/vendor/example/example.js").AssertOK()
}

func TestThePluginInstallsItsSettings(t *testing.T) {
	if config := example.ConfigOf(newApp(t).Context()); config == nil {
		t.Error("the application has no settings of the plugin")
	}
}
