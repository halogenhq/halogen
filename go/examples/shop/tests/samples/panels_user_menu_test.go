package samples

import (
	"fmt"
	"net/url"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	usermenu "shop/docs/panels/user-menu/admin"
	"shop/models"
	"shop/tests"
)

func TestMenuLanguageAndCancellation(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages = []laravel.Package{react.New(), usermenu.WithIdentity()}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	now := date.Now(client.Context())
	old := client.Create(factories.Order, func(o *models.Order) { o.PlacedAt = now.Add(-8 * 24 * time.Hour) })
	recent := client.Create(factories.Order, func(o *models.Order) { o.PlacedAt = now })
	paid := client.Create(factories.Order, func(o *models.Order) {
		o.PlacedAt = old.PlacedAt
		o.Status = models.OrderStatusProcessing
	})
	const run = "/admin/user-menu/actions/cancel-unpaid-orders"
	client.ActingAs(&staff).PostJSON(run, map[string]any{}).AssertForbidden()
	client.AssertDatabaseHas("orders", db.Values{"id": old.ID, "status": "pending"})
	browser := client.ActingAs(&admin).Client
	browser.Get("/admin").AssertOK().AssertProp("auth.user.name", admin.Name+" (admin)").
		AssertProp("auth.user.avatarUrl", fmt.Sprintf("/avatars/%d.png", admin.ID)).
		AssertProp("panel.userMenu.groups.1.0.action.name", "cancel-unpaid-orders")
	browser.From("/admin").Put("/admin/locale", url.Values{"locale": {"es"}}).AssertRedirect("/admin").AssertProp("panel.locale", "es")
	browser.From("/admin").PostJSON(run, map[string]any{}).AssertRedirect("/admin")
	client.AssertDatabaseHas("orders", db.Values{"id": old.ID, "status": "cancelled", "lock_version": old.LockVersion + 1})
	client.AssertDatabaseHas("orders", db.Values{"id": recent.ID, "status": "pending"})
	client.AssertDatabaseHas("orders", db.Values{"id": paid.ID, "status": "processing"})
}
