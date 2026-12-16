package admin

//#region resources/global-search/6
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the shop's customers, whose results offer to write to them.
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		GloballySearchableAttributes(func(c *models.Customer) []any { return []any{&c.Name, &c.Email} }).
		GlobalSearchResultActionsFunc(func(_ context.Context, c *models.Customer) ([]halogen.GlobalSearchAction, error) {
			return []halogen.GlobalSearchAction{
				{Name: "email", Label: "Email", URL: "mailto:" + c.Email},
			}, nil
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion resources/global-search/6
