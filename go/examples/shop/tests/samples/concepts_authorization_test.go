package samples

import (
	"fmt"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	authorization "shop/docs/concepts/authorization/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestStaffCanEditAnOrderButCannotDeleteItOrChangeAPhoneNumber(t *testing.T) {
	panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders().Policy(authorization.OrderPolicy()), admin.Customers().Form(authorization.ContactForm),
			admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), admin.Notifications, panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	manager := client.Create(factories.User)
	order := client.Create(factories.Order)
	customer := client.Create(factories.Customer, func(c *models.Customer) { c.Phone = new("555-0101") })
	reader := client.ActingAs(&staff).Client
	writer := client.ActingAs(&manager).Client
	record := "/admin/orders/" + order.Number
	reader.Get(record + "/edit").AssertOK()
	halogentest.CallAction(reader, record, "delete", nil).AssertForbidden()
	halogentest.CallAction(writer, record, "delete", nil).AssertRedirect("/admin/orders")

	edit := fmt.Sprintf("/admin/customers/%d/edit", customer.ID)
	halogentest.ReadFormPage(t, writer.Get(edit).AssertOK()).AssertFormFieldExists("phone")
	page := reader.Get(edit).AssertOK().AssertPropMissing("record.phone")
	input := halogentest.ReadFormPage(t, page).AssertFormFieldDoesNotExist("phone").Submitted()
	input["phone"] = "555-0102"
	input["name"] = "Mai Pham"
	halogentest.ResourceAt("/admin/customers").Update(t, reader, customer.ID, input).AssertRedirect(edit)
	saved, err := model.Find[models.Customer](client.Context(), customer.ID)
	if err != nil || saved.Name != "Mai Pham" || saved.Phone == nil || *saved.Phone != "555-0101" {
		t.Fatalf("unexpected customer after staff edit: %+v, %v", saved, err)
	}
}
