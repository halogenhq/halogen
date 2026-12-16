// Package tests holds the test of the Go edition's page "Keep an activity
// log" (docs/go/resources/activity-log.md).
package tests

import (
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/resources/activity-log/admin"
	"shop/docs/resources/activity-log/migrations"
	"shop/models"
	"shop/tests"
)

// start returns Shop with its panel keeping the activity log.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages[len(o.Packages)-1] = shop.Panel().ActivityLog(admin.ActivityLog)
	}))
}

//#region resources/activity-log/9

func TestANewCountryIsInTheOrdersHistory(t *testing.T) {
	client := start(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.ShippingCountry = "Mexico" })
	browser := client.ActingAs(&staff).Client
	const orders = "/admin/orders"
	edit := browser.Get(orders + "/" + order.Number + "/edit").AssertOK()
	input := halogentest.ReadFormPage(t, edit).Submitted()
	input["shipping_country"] = "Canada"

	halogentest.ResourceAt(orders).SubmittedFrom(t, edit).Update(t, browser, order.Number, input).
		AssertRedirect(orders + "/" + order.Number + "/edit")

	halogentest.AssertActivityLogged(t, client.Context(), admin.ActivityLog, "/admin", "orders", order.ID,
		func(entry activitylog.Entry) bool {
			return entry.Event == "updated" &&
				entry.UserID != nil && *entry.UserID == staff.AuthIdentifier() &&
				slices.ContainsFunc(entry.Changes.V, func(change halogen.FieldChange) bool {
					return change.Field == "shipping_country"
				})
		})
}

//#endregion resources/activity-log/9
