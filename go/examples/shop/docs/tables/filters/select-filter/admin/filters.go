// Package admin holds the select filter's samples of the page "Filters"
// (docs/tables/filters.md).
package admin

import (
	"context"
	"fmt"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/select-filter-3

// StageFilter offers two of the orders' statuses, in the team's words.
func StageFilter(o *models.Order) *table.SelectFilter {
	return table.NewSelectFilter(&o.Status).Options(
		form.Option(string(models.OrderStatusPending), "Waiting for payment"),
		form.Option(string(models.OrderStatusProcessing), "Being packed"),
	)
}

//#endregion tables/filters/select-filter-3

//#region tables/filters/select-filter-enum

// AnyStage offers every status, by its label.
func AnyStage(o *models.Order) *table.SelectFilter {
	return table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...)
}

//#endregion tables/filters/select-filter-enum

//#region tables/filters/select-filter-4

// StatusFilter offers every product status, any of several.
func StatusFilter(p *models.Product) *table.SelectFilter {
	return table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...).Multiple()
}

//#endregion tables/filters/select-filter-4

//#region tables/filters/select-filter-placeholder

// PromptedStatus words the choice that clears the filter.
func PromptedStatus(p *models.Product) *table.SelectFilter {
	return table.NewSelectFilter(&p.Status).
		EnumOptions(models.ProductStatuses...).
		Placeholder("Any status")
}

//#endregion tables/filters/select-filter-placeholder

//#region tables/filters/select-filter-5

// RegionFilter also finds the customers without a region.
func RegionFilter(c *models.Customer) *table.SelectFilter {
	return table.NewSelectFilter(&c.Region).
		Options(form.Option("CA", "California"), form.Option("NY", "New York"), form.Option("TX", "Texas")).
		EmptyOption().
		EmptyOptionLabel("No region")
}

//#endregion tables/filters/select-filter-5

//#region tables/filters/select-filter-6

// OpenFilter opens the orders on those still to ship.
func OpenFilter(o *models.Order) *table.SelectFilter {
	return table.NewSelectFilter(&o.Status).
		EnumOptions(models.OrderStatuses...).
		Multiple().
		Default([]models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing})
}

//#endregion tables/filters/select-filter-6

//#region tables/filters/options-with

// CountryFilter offers the countries that the shop has shipped to.
func CountryFilter(o *models.Order) *table.SelectFilter {
	return table.NewSelectFilter(&o.ShippingCountry).OptionsFunc(shippedTo)
}

func shippedTo(ctx context.Context, _ *models.User) ([]schema.SelectOption, error) {
	countries, err := model.Query[models.Order]().
		Distinct().
		OrderBy("shipping_country").
		Pluck[string](ctx, "shipping_country")
	if err != nil {
		return nil, err
	}

	return countryOptions(countries), nil
}

//#endregion tables/filters/options-with

//#region tables/filters/select-filter-1

// CustomerFilter offers the customers by name.
func CustomerFilter(o *models.Order) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&o.Customer, &o.Customer.Name)
}

//#endregion tables/filters/select-filter-1

//#region tables/filters/select-filter-7

// PreloadedCustomers searches the customers, its first ones loaded with the list.
func PreloadedCustomers(o *models.Order) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&o.Customer, &o.Customer.Name).Searchable().Preload()
}

//#endregion tables/filters/select-filter-7

//#region tables/filters/select-filter-8

// ShelfFilter offers the categories under another.
func ShelfFilter(p *models.Product) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&p.Category, &p.Category.Name).
		Scope(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
			return query.WhereNotNull("parent_id")
		})
}

//#endregion tables/filters/select-filter-8

//#region tables/filters/select-filter-9

// LabelledCustomerFilter names each customer with their address.
func LabelledCustomerFilter(o *models.Order) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&o.Customer, &o.Customer.Name).
		OptionLabelFunc(func(_ context.Context, customer *models.Customer) string {
			return fmt.Sprintf("%s (%s)", customer.Name, customer.Email)
		})
}

//#endregion tables/filters/select-filter-9

//#region tables/filters/select-filter-customer-country

// CustomerCountryFilter keeps the orders of the customers who live in the
// chosen countries, among those that customers live in.
func CustomerCountryFilter() *table.QuerySelectFilter {
	return table.NewQuerySelectFilter("customer_country").
		Label("Customer’s country").
		Multiple().
		SearchResultsFunc(countriesMatching).
		OptionLabelsFunc(countryLabels).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ *models.User, countries []string) (*model.Builder[models.Order], error) {
			customers := model.Query[models.Customer]().WhereIn("country", countries).Select("id")
			return query.WhereIn("customer_id", customers), nil
		})
}

//#endregion tables/filters/select-filter-customer-country

//#region tables/filters/select-filter-countries

// countriesMatching returns the first 50 countries that customers live in
// whose name holds search.
func countriesMatching(ctx context.Context, search string) ([]schema.SelectOption, error) {
	countries, err := model.Query[models.Customer]().
		WhereContains("country", search).
		Distinct().
		OrderBy("country").
		Limit(50).
		Pluck[string](ctx, "country")
	if err != nil {
		return nil, err
	}

	return countryOptions(countries), nil
}

// countryLabels returns each of countries that a customer lives in.
func countryLabels(ctx context.Context, countries []string) ([]schema.SelectOption, error) {
	known, err := model.Query[models.Customer]().WhereIn("country", countries).Distinct().Pluck[string](ctx, "country")
	if err != nil {
		return nil, err
	}

	return countryOptions(known), nil
}

func countryOptions(countries []string) []schema.SelectOption {
	options := make([]schema.SelectOption, len(countries))
	for i, country := range countries {
		options[i] = schema.SelectOption{Value: country, Label: country}
	}

	return options
}

//#endregion tables/filters/select-filter-countries
