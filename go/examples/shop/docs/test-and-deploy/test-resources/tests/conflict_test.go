package tests

//#region test-and-deploy/test-resources/6
import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAStaleSaveKeepsTheOtherAddress(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.ShippingCountry = "Vietnam" })
	browser := client.ActingAs(&staff).Client
	const list = "/admin/orders"
	edit := browser.Get(list + "/" + order.Number + "/edit").AssertOK()
	input := halogentest.ReadFormPage(t, edit).Submitted()
	orders := halogentest.ResourceAt(list).SubmittedFrom(t, edit).
		AtVersion(edit.Prop[schema.RecordVersion]("record.$version"))
	input["shipping_country"] = "Japan"
	orders.Update(t, browser, order.Number, input).AssertRedirect(list + "/" + order.Number + "/edit")

	input["shipping_country"] = "Thailand"
	orders.Update(t, browser, order.Number, input).
		AssertFlash("conflict.theirs.shipping_country", "Japan")
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "shipping_country": "Japan"})
}

//#endregion test-and-deploy/test-resources/6
