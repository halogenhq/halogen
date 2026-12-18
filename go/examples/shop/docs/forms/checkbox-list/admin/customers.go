// Package admin holds the samples of the Go edition's page "CheckboxList"
// (docs/go/forms/checkbox-list.md) that a panel's package holds.
package admin

//#region forms/checkbox-list/1
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people who buy from the shop, whose form checks the
// newsletters each of them asked for.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
				form.NewCheckboxList(&c.Newsletters).
					EnumOptions(models.Newsletters...).
					Descriptions(models.NewsletterDescriptions()).
					Columns(2).
					BulkToggleable(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/checkbox-list/1

//#region forms/checkbox-list/3

// NewslettersForm offers two of the newsletters, in words of the shop's own.
func NewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).Options(
			form.Option(string(models.NewsletterNewArrivals), "What's new this week"),
			form.Option(string(models.NewsletterOffers), "Sales and coupons"),
		),
	)
}

//#endregion forms/checkbox-list/3

//#region forms/checkbox-list/option-groups

// GroupedNewslettersForm shows the newsletters that save the customer money
// under a heading of their own.
func GroupedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			Options(form.Option(string(models.NewsletterNewArrivals), "New arrivals")).
			OptionGroups(form.NewOptionGroup("Savings",
				form.Option(string(models.NewsletterOffers), "Offers"),
				form.Option(string(models.NewsletterBackInStock), "Back in stock"),
			)),
	)
}

//#endregion forms/checkbox-list/option-groups

//#region forms/checkbox-list/4

// EnumNewslettersForm offers every newsletter, by its label.
func EnumNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).EnumOptions(models.Newsletters...),
	)
}

//#endregion forms/checkbox-list/4

//#region forms/checkbox-list/5

// SignedUpForm signs a new customer up for the new arrivals and the
// products back in stock.
func SignedUpForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Default(string(models.NewsletterNewArrivals), string(models.NewsletterBackInStock)),
	)
}

//#endregion forms/checkbox-list/5

//#region forms/checkbox-list/6

// DescribedNewslettersForm says under each newsletter what it sends.
func DescribedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Descriptions(models.NewsletterDescriptions()),
	)
}

//#endregion forms/checkbox-list/6

//#region forms/checkbox-list/7

// WishlistNewslettersForm shows the back-in-stock newsletter without
// letting the team check it: it follows a customer's wishlist, which the
// store sets up.
func WishlistNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			DisabledOptionsFunc(func(_ context.Context, newsletter string) bool {
				return newsletter == string(models.NewsletterBackInStock)
			}),
	)
}

//#endregion forms/checkbox-list/7

//#region forms/checkbox-list/8

// TwoNewslettersForm signs a customer up for two newsletters at most.
func TwoNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).EnumOptions(models.Newsletters...).MaxItems(2),
	)
}

//#endregion forms/checkbox-list/8

//#region forms/checkbox-list/9

// NewsletterColumnsForm lays the newsletters out in three columns from a
// medium container up.
func NewsletterColumnsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 3)),
	)
}

//#endregion forms/checkbox-list/9

var panels = halogen.For[models.User]()
