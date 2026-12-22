// Package admin holds the customers' resource of the page "Resource pages"
// (docs/resources/listing-records.md).
package admin

//#region resources/creating-records/form
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

var panels = halogen.For[models.User]()

// Customers lets the team enter one customer at a time.
func Customers() *halogen.Resource[models.Customer, models.User] {
	customers := panels.NewResource[models.Customer]()
	return customers.
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		WithoutStickyFormActions().
		CreateHeaderActions(action.NewResourceURLAction("All customers").URLFunc(
			func(ctx context.Context, _ *models.User) (string, error) {
				return customers.IndexURL(ctx)
			},
		)).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			).MaxWidth(schema.WidthLG)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable()).WithoutCreateAnother()
		})
}

//#endregion resources/creating-records/form

//#region resources/pages/create-page-1

func returnToList(customers *halogen.Resource[models.Customer, models.User]) {
	customers.CreatePageRedirectFunc(func(*models.Customer) halogen.RedirectPage {
		return halogen.RedirectPageIndex
	})
}

//#endregion resources/pages/create-page-1

//#region resources/creating-records/notification

func notifyOnCreate(customers *halogen.Resource[models.Customer, models.User]) {
	customers.CreatedNotificationFunc(func(_ context.Context, c *models.Customer) (*halogen.Notification, error) {
		return Welcome(c.Name), nil
	})
}

//#endregion resources/creating-records/notification

//#region resources/creating-records/welcome

// Welcome names the customer the team just added.
func Welcome(name string) *halogen.Notification {
	return halogen.NewNotification("Customer created").Status(schema.StatusSuccess).Body(name)
}

//#endregion resources/creating-records/welcome
