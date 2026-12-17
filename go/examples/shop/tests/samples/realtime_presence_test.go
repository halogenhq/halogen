package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"shop/admin"
	"shop/database/factories"
	presence "shop/docs/realtime/presence/admin"
	"shop/tests"
)

func TestOrderEditorShowsTheTeamRole(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		panel := admin.ContentLocales(presence.Panel()).DatabaseNotifications(admin.Notifications).
			Resources(admin.Orders(), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		o.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	client.ActingAs(&staff).Get("/admin/orders/"+order.Number+"/edit").AssertOK().
		AssertInertia("Halogen/Resources/Edit").AssertProp("auth.user.name", staff.Name+" (staff)")
}
