// Package tests holds the tests of the Go edition's page "Discuss records
// and pages" (docs/go/realtime/discussions.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/realtime/discussions/admin"
	"shop/docs/realtime/discussions/migrations"
	"shop/models"
	"shop/tests"
)

// start returns Shop with a panel whose orders and shipping desk have
// discussions.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages = []laravel.Package{react.New(), admin.Notifications, admin.Discussions, admin.Panel().
			Resources(admin.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags()).
			Pages(admin.ShippingDeskPage())}
	}))
}

// #region realtime/discussions/7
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

	halogentest.AssertDiscussionNotified(t, notifications, admin)
}

//#endregion realtime/discussions/7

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
