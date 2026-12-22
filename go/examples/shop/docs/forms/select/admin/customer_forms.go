package admin

import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/select/5

// GroupedCountriesForm offers the countries under their continents.
func GroupedCountriesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).OptionGroups(
			form.NewOptionGroup("North America",
				form.Option("Canada", "Canada"),
				form.Option("United States", "United States"),
			),
			form.NewOptionGroup("Europe",
				form.Option("France", "France"),
				form.Option("Germany", "Germany"),
			),
		),
	)
}

//#endregion forms/select/5

//#region forms/select/country

// CountryCodeForm writes the country's two-letter code.
func CountryCodeForm(c *models.Customer) *form.Form {
	return form.New(form.NewCountrySelect(&c.Country).Required())
}

//#endregion forms/select/country

//#region forms/select/preferred

// LeadingCountriesForm offers every country, with the two that most customers
// live in first.
func LeadingCountriesForm(c *models.Customer) *form.Form {
	return form.New(form.NewCountrySelect(&c.Country).Preferred("US", "GB"))
}

//#endregion forms/select/preferred

//#region forms/select/9

// WelcomeNewslettersForm signs a customer up for the new arrivals unless the
// team chooses otherwise.
func WelcomeNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Multiple().
			Default([]models.Newsletter{models.NewsletterNewArrivals}),
	)
}

//#endregion forms/select/9

//#region forms/select/11

// NewslettersForm chooses the newsletters the customer asked for.
func NewslettersForm(c *models.Customer) *form.Form {
	return form.New(form.NewSelect(&c.Newsletters).EnumOptions(models.Newsletters...).Multiple())
}

//#endregion forms/select/11

//#region forms/select/12

// OneOrTwoNewslettersForm takes one newsletter or two.
func OneOrTwoNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Multiple().
			MinItems(1).
			MaxItems(2),
	)
}

//#endregion forms/select/12

//#region forms/select/13

// OrderedNewslettersForm keeps the newsletters in the order the team puts
// them: the customer's welcome email leads with the first.
func OrderedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Multiple().
			Reorderable(),
	)
}

//#endregion forms/select/13

//#region forms/select/14

// SearchableCountryForm lets the team type to narrow the countries.
func SearchableCountryForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).
			Options(form.Option("Canada", "Canada"), form.Option("United States", "United States")).
			Searchable(),
	)
}

//#endregion forms/select/14

//#region forms/select/16

// DescribedNewslettersForm says under each newsletter what it sends.
func DescribedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Multiple().
			Descriptions(models.NewsletterDescriptions()),
	)
}

//#endregion forms/select/16

//#region forms/select/20

// CountryAboveForm opens the countries above the select.
func CountryAboveForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).
			Options(form.Option("Canada", "Canada"), form.Option("United States", "United States")).
			Position(schema.SelectPositionTop),
	)
}

//#endregion forms/select/20

//#region forms/select/21

// DiscountPrefixForm names the discount before its choices.
func DiscountPrefixForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Discount).
			Options(form.Option("0", "0"), form.Option("5", "5"), form.Option("10", "10"), form.Option("15", "15")).
			Prefix("Discount"),
	)
}

//#endregion forms/select/21

//#region forms/select/22

// DiscountSuffixForm shows the discount's unit after its choices.
func DiscountSuffixForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Discount).
			Options(form.Option("0", "0"), form.Option("5", "5"), form.Option("10", "10"), form.Option("15", "15")).
			Suffix("% off"),
	)
}

//#endregion forms/select/22

//#region forms/select/placeholder

// StateForm keeps the state once the team has chosen one.
func StateForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Region).
			Options(form.Option("CA", "California"), form.Option("NY", "New York"), form.Option("TX", "Texas")).
			Placeholder("Choose a state").
			WithoutSelectablePlaceholder(),
	)
}

//#endregion forms/select/placeholder

//#region forms/select/no-options-message

// RegionMessagesForm says why some countries offer no region.
func RegionMessagesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Region).
			OptionsFunc(regions, &c.Country).
			LoadingMessage("Loading the regions...").
			NoOptionsMessage("Addresses in this country have no region."),
	)
}

//#endregion forms/select/no-options-message

// regions offers none.
func regions(context.Context, []string) ([]schema.SelectOption, error) {
	return nil, nil
}

//#region forms/select/wrapping

// OneLineNewslettersForm keeps each newsletter on one line.
func OneLineNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			WithoutOptionLabelWrapping(),
	)
}

//#endregion forms/select/wrapping

//#region forms/select/max-items-for-processing

// CappedNewslettersForm refuses a request that sends more than 20.
func CappedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Multiple().
			MaxItemsForProcessing(20),
	)
}

//#endregion forms/select/max-items-for-processing

//#region forms/select/distinct-sibling-options

// AddressLabelsForm gives each kind of address to one address alone.
func AddressLabelsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewSelect(&a.Label).
					Options(form.Option("home", "Home"), form.Option("work", "Work"), form.Option("warehouse", "Warehouse")).
					DistinctSiblingOptions().
					Required(),
			}
		}),
	)
}

//#endregion forms/select/distinct-sibling-options
