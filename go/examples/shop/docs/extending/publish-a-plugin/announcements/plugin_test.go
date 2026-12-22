package announcements_test

import (
	"cmp"
	"context"
	"os"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/bootstrap"
	"shop/docs/extending/publish-a-plugin/announcements"
)

// The user 1 alone publishes announcements.
type colleague struct{ ID int64 }

func (c colleague) AuthIdentifier() string        { return strconv.FormatInt(c.ID, 10) }
func (colleague) AuthPassword() string            { return "" }
func (colleague) AuthRememberToken() string       { return "" }
func (c colleague) CanPublishAnnouncements() bool { return c.ID == 1 }

func TestTheAnnouncementsAskTheApplicationsUserWhoPublishes(t *testing.T) {
	everyone := func() auth.Ability[colleague] { return func(context.Context, *colleague) error { return nil } }
	announced := halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(announcements.New[colleague]())
	client := laraveltest.New(t, laravel.Options{Drivers: bootstrap.Options().Drivers, Packages: []laravel.Package{announced}},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase)
	publisher, reader := client.ActingAs(&colleague{ID: 1}).Client.WithoutRedirects(), client.ActingAs(&colleague{ID: 2}).Client
	const list = "/admin/announcements"
	closed := map[string]any{"title": "Closed on Friday"}

	reader.Get(list).AssertOK()
	halogentest.AssertNotified(t, reader.From(list).PostJSON(list, closed), schema.StatusDanger, "This action is unauthorized.")
	publisher.From(list).PostJSON(list, closed).AssertFound()
	client.AssertDatabaseHas("announcements", db.Values{"title": "Closed on Friday"})
}

// As the plugin directory's check runs it, over the user type that the module exports.
func TestTheAnnouncementsConformOverTheirOwnUser(t *testing.T) {
	everyone := func() auth.Ability[announcements.CheckUser] {
		return func(context.Context, *announcements.CheckUser) error { return nil }
	}
	checked := halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(announcements.New[announcements.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "announcements", os.DirFS(t.TempDir()))
}
