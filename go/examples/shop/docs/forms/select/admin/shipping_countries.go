package admin

//#region forms/select/7
import (
	"context"
	"slices"
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// shippingCountries are the countries the shop ships to, by name.
var shippingCountries = []string{
	"Australia", "Canada", "France", "Germany", "Japan", "Spain", "United Kingdom", "United States",
}

// countriesMatching returns the first 50 countries whose name holds search.
func countriesMatching(_ context.Context, search string) ([]schema.SelectOption, error) {
	search = strings.ToLower(search)
	var options []schema.SelectOption
	for _, country := range shippingCountries {
		if len(options) == 50 {
			break
		}
		if strings.Contains(strings.ToLower(country), search) {
			options = append(options, schema.SelectOption{Value: country, Label: country})
		}
	}

	return options, nil
}

// shippingCountry labels each value that is a country the shop ships to,
// and leaves out any other.
func shippingCountry(_ context.Context, values []string) ([]schema.SelectOption, error) {
	var options []schema.SelectOption
	for _, value := range values {
		if slices.Contains(shippingCountries, value) {
			options = append(options, schema.SelectOption{Value: value, Label: value})
		}
	}

	return options, nil
}

// ShippingCountryForm finds the order's country on the server as the team
// types.
func ShippingCountryForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.ShippingCountry).
			SearchResultsFunc(countriesMatching).
			OptionLabelsFunc(shippingCountry),
	)
}

//#endregion forms/select/7

//#region forms/select/messages

// CountryMessagesForm words each step of the search.
func CountryMessagesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.ShippingCountry).
			SearchResultsFunc(countriesMatching).
			OptionLabelsFunc(shippingCountry).
			SearchPrompt("Type the name of a country.").
			SearchingMessage("Looking for countries...").
			NoSearchResultsMessage("We don't ship there yet."),
	)
}

//#endregion forms/select/messages
