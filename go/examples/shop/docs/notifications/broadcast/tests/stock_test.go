// Package tests holds the test of the Go edition's page "Broadcast a
// notification" (docs/go/notifications/broadcast.md).
package tests

//#region notifications/broadcast/6
import (
	"testing"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	stock "shop/docs/notifications/broadcast/admin"
	"shop/models"
	"shop/tests"
)

func TestTheAdminsSeeAProductSellOut(t *testing.T) {
	client := tests.New(t)
	broadcasts := broadcasttest.New(client)
	admin := client.Create(factories.User)
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := stock.AnnounceSoldOut(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertNotificationBroadcast(t, broadcasts, admin, product.Name+" sold out")
}

//#endregion notifications/broadcast/6
