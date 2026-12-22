// Package tests holds the tests for docs/panels/collaboration.md.
package tests

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/panels/collaboration/discussions/admin"
	"shop/docs/panels/collaboration/discussions/migrations"
	"shop/models"
	"shop/tests"
)

// start returns Shop with a panel whose orders and shipping desk have
// discussions.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages = []laravel.Package{shop.ForProducts(admin.Panel()).
			Resources(admin.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags()).
			Pages(admin.ShippingDeskPage())}
	}))
}

//#region panels/collaboration/discussions-7

func TestAMentionNotifiesTheAdmin(t *testing.T) {
	client := start(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	order, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	notifications := notificationtest.New(client)

	halogentest.PostMessage(client.ActingAs(&staff).Client, "/admin/orders/"+order.Number,
		halogentest.NewMessageInput("Can we ship this one today?").Mention(admin)).AssertCreated()

	halogentest.AssertDiscussionNotifiedWhere(t, notifications, admin, func(n schema.Notification) bool {
		return strings.Contains(*n.Actions[0].URL, "/admin/orders/"+order.Number)
	})
}

//#endregion panels/collaboration/discussions-7

func TestAClosedOrdersDiscussionIsReadOnly(t *testing.T) {
	client := start(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusDelivered).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	halogentest.PostMessage(client.ActingAs(&staff).Client, "/admin/orders/"+order.Number,
		halogentest.NewMessageInput("Did it arrive?")).AssertForbidden()
	halogentest.PageDiscussion(client.ActingAs(&staff).Client, "/admin/shipping-desk").AssertOK()
}
