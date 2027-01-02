// Package admin holds the samples of the page "Checkbox List"
// (docs/forms/checkbox-list.md) that a panel's package holds.
package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/checkbox-list/option-groups

// GroupedNewslettersForm shows the newsletters about products apart from the
// one that saves the customer money.
func GroupedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			OptionGroups(
				form.NewOptionGroup("Products").
					EnumOptions(models.NewsletterNewArrivals, models.NewsletterBackInStock),
				form.NewOptionGroup("Savings", form.Option(string(models.NewsletterOffers), "Offers")),
			),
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

//#region forms/checkbox-list/dependent

// newslettersFor returns the newsletters for the customer's country. The
// coupons are for orders that ship in the United States.
func newslettersFor(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	newsletters := []schema.SelectOption{
		{Value: "new_arrivals", Label: "New arrivals"},
		{Value: "back_in_stock", Label: "Back in stock"},
	}
	if parents[0] == "United States" {
		newsletters = append(newsletters, schema.SelectOption{Value: "offers", Label: "Offers"})
	}

	return newsletters, nil
}

// CountryNewslettersForm offers the newsletters for the chosen country.
func CountryNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewCheckboxList(&c.Newsletters).OptionsFunc(newslettersFor, &c.Country),
	)
}

//#endregion forms/checkbox-list/dependent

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

//#region forms/checkbox-list/default-with

// CounterSignUpForm signs a customer whom the staff enter at the
// counter up for the new arrivals.
func CounterSignUpForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			DefaultFunc(func(ctx context.Context) (db.JSON[[]models.Newsletter], error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return db.JSON[[]models.Newsletter]{}, nil
				}
				return db.JSON[[]models.Newsletter]{V: []models.Newsletter{models.NewsletterNewArrivals}}, nil
			}),
	)
}

//#endregion forms/checkbox-list/default-with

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

//#region forms/checkbox-list/cards

// NewsletterCardsForm draws each newsletter as a card with its icon.
func NewsletterCardsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Descriptions(models.NewsletterDescriptions()).
			Cards().
			Icons(map[string]schema.Icon{
				"new_arrivals":  schema.IconSparkles,
				"offers":        schema.IconBadgePercent,
				"back_in_stock": schema.IconPackageCheck,
			}),
	)
}

//#endregion forms/checkbox-list/cards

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

//#region forms/checkbox-list/min-items

// PairOfNewslettersForm signs a customer up for two newsletters at least.
func PairOfNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			MinItems(2),
	)
}

//#endregion forms/checkbox-list/min-items

//#region forms/checkbox-list/8

// TwoNewslettersForm signs a customer up for two newsletters at most.
func TwoNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).EnumOptions(models.Newsletters...).MaxItems(2),
	)
}

//#endregion forms/checkbox-list/8

//#region forms/checkbox-list/max-items-for-processing

// LongNewslettersForm reads up to a thousand values of a request.
func LongNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			MaxItemsForProcessing(1000),
	)
}

//#endregion forms/checkbox-list/max-items-for-processing

//#region forms/checkbox-list/bulk-toggleable

// AllNewslettersForm checks or clears every newsletter at once.
func AllNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			BulkToggleable(),
	)
}

//#endregion forms/checkbox-list/bulk-toggleable

//#region forms/checkbox-list/columns

// TwoColumnsForm lays the newsletters out in two columns.
func TwoColumnsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Columns(2),
	)
}

//#endregion forms/checkbox-list/columns

//#region forms/checkbox-list/grid-direction

// DownColumnsForm fills the first column before the second.
func DownColumnsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Columns(2).
			GridDirection(schema.GridDirectionColumn),
	)
}

//#endregion forms/checkbox-list/grid-direction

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
