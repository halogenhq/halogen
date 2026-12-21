package samples

import (
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	authorization "shop/docs/users-and-access/authorization/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheReportSaysWhatTheStaffMayDo(t *testing.T) {
	panel := shop.Panel()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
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
	} {
		if !slices.Contains(lines, want) {
			t.Errorf("the report has no line %q: %v", want, lines)
		}
	}
}

func TestTheReportListsADeclaredAbilityAlone(t *testing.T) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(authorization.Products())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
	for role, want := range map[models.Role]string{models.RoleStaff: "denied", models.RoleAdmin: "allowed"} {
		member := client.Create(factories.User, func(u *models.User) { u.Role = role })
		lines, err := authorization.AccessReport(client.Context(), panel, &member)
		if err != nil {
			t.Fatal(err)
		}
		if line := "products: ProductPolicy::view_cost " + want; !slices.Contains(lines, line) {
			t.Errorf("the report has no line %q: %v", line, lines)
		}
		// The panel's access is a plain function, which has no name.
		if slices.ContainsFunc(lines, func(line string) bool { return strings.Contains(line, "view_panel") }) {
			t.Errorf("the report lists the panel's plain access: %v", lines)
		}
	}
}

func TestAnUnverifiedAdminDoesntChangeTheProducts(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{shop.Panel().AuthorizeFunc(authorization.VerifiedCatalog)}
	}))
	verified := client.Create(factories.User)
	unverified := client.Create(factories.User, func(u *models.User) { u.EmailVerifiedAt = nil })
	client.ActingAs(&verified).Get("/admin/products/create").AssertOK()
	client.ActingAs(&unverified).Get("/admin/products/create").AssertForbidden()
	client.ActingAs(&unverified).Get("/admin/orders/create").AssertOK()
}

func TestOnlyAnAdminCancelsAnOrder(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(authorization.Orders())
		options.Packages = []laravel.Package{panel}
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
