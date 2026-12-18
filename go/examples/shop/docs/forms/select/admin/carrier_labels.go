package admin

//#region forms/select/8
import (
	"context"
	"slices"
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// carrierCountries are the countries the carrier delivers to.
var carrierCountries = []string{"Canada", "United States"}

// carrierCountriesMatching returns the countries whose name holds search.
func carrierCountriesMatching(_ context.Context, search string) ([]schema.SelectOption, error) {
	search = strings.ToLower(search)
	var options []schema.SelectOption
	for _, country := range carrierCountries {
		if strings.Contains(strings.ToLower(country), search) {
			options = append(options, schema.SelectOption{Value: country, Label: country})
		}
	}

	return options, nil
}

// carrierLabels labels each country in capitals, as the carrier's labels
// print it.
func carrierLabels(_ context.Context, values []string) ([]schema.SelectOption, error) {
	var options []schema.SelectOption
	for _, value := range values {
		if slices.Contains(carrierCountries, value) {
			options = append(options, schema.SelectOption{Value: value, Label: strings.ToUpper(value)})
		}
	}

	return options, nil
}

// CarrierCountryForm keeps the order's country and shows it in capitals.
func CarrierCountryForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.ShippingCountry).
			SearchResultsFunc(carrierCountriesMatching).
			OptionLabelsFunc(carrierLabels),
	)
}

//#endregion forms/select/8
