package admin

import (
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
