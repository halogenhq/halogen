// Package tests holds the test of the Go edition's page "Keep database
// notifications" (docs/go/notifications/database.md).
package tests

//#region notifications/database/13
import (
	"strings"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	stock "shop/docs/notifications/database/admin"
	"shop/models"
	"shop/tests"
)

func TestTheAdminsHearOfASoldOutProduct(t *testing.T) {
	client := tests.New(t)
	notifications := notificationtest.New(client)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := stock.TellSoldOut(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, admin, func(sent schema.Notification) bool {
		return strings.HasSuffix(sent.Title, "sold out")
	})
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, staff)
}

//#endregion notifications/database/13
