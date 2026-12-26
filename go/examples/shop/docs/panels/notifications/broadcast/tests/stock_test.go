// Package tests holds the test for docs/panels/notifications.md.
package tests

import (
	"testing"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/panels/notifications/broadcast/admin"
	"shop/models"
	"shop/tests"
)

//#region panels/notifications/broadcast-6

func TestTheAdminsSeeAProductSellOut(t *testing.T) {
	client := tests.New(t)
	broadcasts := broadcasttest.New(client)
	owner := client.Create(factories.User)
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := admin.AnnounceSoldOut(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertNotificationBroadcast(t, broadcasts, owner, product.Name+" sold out")
}

//#endregion panels/notifications/broadcast-6
