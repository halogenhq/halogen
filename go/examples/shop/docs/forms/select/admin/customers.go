// Package admin holds the samples of the Go edition's page "Select"
// (docs/go/forms/select.md) that a panel's package holds.
package admin

//#region forms/select/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// countries are the countries the shop ships to.
var countries = []string{"Canada", "France", "Germany", "United Kingdom", "United States"}

// countryOptions offers each country under its own name.
func countryOptions() []schema.SelectOption {
	options := make([]schema.SelectOption, len(countries))
	for i, country := range countries {
		options[i] = form.Option(country, country)
	}

	return options
}

// Customers is the people who buy from the shop, whose form chooses each
// one's country from those the shop ships to, and the newsletters they asked
// for.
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
				form.NewSelect(&c.Country).
					Options(countryOptions()...).
					Searchable().
					Required(),
				form.NewSelect(&c.Newsletters).
					EnumOptions(models.Newsletters...).
					Descriptions(models.NewsletterDescriptions()).
					Multiple(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/select/1
