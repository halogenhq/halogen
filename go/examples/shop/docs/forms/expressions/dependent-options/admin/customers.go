// Package admin holds the samples of the page "Make options follow other
// fields" (docs/forms/conditional-fields.md).
package admin

//#region forms/expressions/dependent-options-1
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people the shop sells to, whose form offers the regions
// of the country a customer lives in.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewSelect(&c.Country).Options(countries...).Searchable().Required(),
				form.NewSelect(&c.Region).
					Label("State, province or territory").
					OptionsFunc(regions, &c.Country),
			).Columns(2)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

// countries are the ones the shop ships to.
var countries = []form.SelectOption{
	form.Option("Australia", "Australia"),
	form.Option("Canada", "Canada"),
	form.Option("Germany", "Germany"),
	form.Option("Japan", "Japan"),
	form.Option("United States", "United States"),
}

// regions returns the regions the shop ships to in the customer's country,
// or none where an address names none.
func regions(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	switch parents[0] {
	case "Australia":
		return named([]string{"ACT", "NSW", "NT", "QLD", "SA", "TAS", "VIC", "WA"}), nil
	case "Canada":
		return named([]string{"AB", "BC", "MB", "NB", "NL", "NS", "NT", "NU", "ON", "PE", "QC", "SK", "YT"}), nil
	case "United States":
		return named([]string{"AL", "AK", "AZ", "CA", "CO", "FL", "NY", "TX", "WA"}), nil
	default:
		return nil, nil
	}
}

// named returns an option for each name, which is also its value.
func named(names []string) []schema.SelectOption {
	options := make([]schema.SelectOption, len(names))
	for i, name := range names {
		options[i] = schema.SelectOption{Value: name, Label: name}
	}

	return options
}

//#endregion forms/expressions/dependent-options-1

var panels = halogen.For[models.User]()
