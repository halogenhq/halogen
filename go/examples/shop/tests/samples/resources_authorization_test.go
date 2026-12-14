package samples

import (
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	authorization "shop/docs/resources/authorization/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheReportSaysWhatTheStaffMayDo(t *testing.T) {
	panel := shop.Panel()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), shop.Notifications, panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	lines, err := authorization.AccessReport(client.Context(), panel, &staff)
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		"products: ProductPolicy::view_any allowed",
		"products: ProductPolicy::create denied",
		"products: ProductPolicy::update depends on the record",
		"orders: OrderPolicy::export allowed",
		"categories: CategoryPolicy::reorder denied",
		"store/settings: Settings::authorize allowed",
	} {
		if !slices.Contains(lines, want) {
			t.Errorf("the report has no line %q: %v", want, lines)
		}
	}
}

func TestAnUnverifiedAdminDoesntChangeTheProducts(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), shop.Notifications, shop.Panel().AuthorizeFunc(authorization.VerifiedCatalog)}
	}))
	verified := client.Create(factories.User)
	unverified := client.Create(factories.User, func(u *models.User) { u.EmailVerifiedAt = nil })
	client.ActingAs(&verified).Get("/admin/products/create").AssertOK()
	client.ActingAs(&unverified).Get("/admin/products/create").AssertForbidden()
	client.ActingAs(&unverified).Get("/admin/orders/create").AssertOK()
}

func TestOnlyAnAdminCancelsAnOrder(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(authorization.Orders())
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	const list = "/admin/orders"
	edit := list + "/" + order.Number + "/edit"
	for _, user := range []*models.User{&staff, &admin} {
		browser := client.ActingAs(user).Client.From(edit)
		page := browser.Get(edit).AssertOK()
		input := halogentest.ReadFormPage(t, page).Submitted()
		input["status"] = models.OrderStatusCancelled
		response := halogentest.ResourceAt(list).SubmittedFrom(t, page).Update(t, browser, order.Number, input)
		if user.Role == models.RoleStaff {
			response.AssertInvalid("status")
		} else {
			response.AssertValid("status")
		}
	}
}
