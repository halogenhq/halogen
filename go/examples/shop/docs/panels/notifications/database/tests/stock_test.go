// Package tests holds the test for docs/panels/notifications.md.
package tests

import (
	"strings"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/docs/panels/notifications/database/admin"
	"shop/models"
	"shop/tests"
)

//#region panels/notifications/database-13

func TestTheAdminsHearOfASoldOutProduct(t *testing.T) {
	client := tests.New(t)
	notifications := notificationtest.New(client)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := admin.TellAdmins(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, owner, func(sent schema.Notification) bool {
		return strings.HasSuffix(sent.Title, "sold out")
	})
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, staff)
}

//#endregion panels/notifications/database-13
