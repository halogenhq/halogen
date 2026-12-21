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

// StageFilter offers two of the orders' statuses, in the team's words.
func StageFilter(o *models.Order) *table.SelectFilter {
	//#region tables/filters/select-filter-3
	return table.NewSelectFilter(&o.Status).Options(
		form.Option(string(models.OrderStatusPending), "Waiting for payment"),
		form.Option(string(models.OrderStatusProcessing), "Packing"),
	)
	//#endregion tables/filters/select-filter-3
}

// StatusFilter offers every product status, any of several.
func StatusFilter(p *models.Product) *table.SelectFilter {
	//#region tables/filters/select-filter-4
	return table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...).Multiple()
	//#endregion tables/filters/select-filter-4
}

// ParentFilter offers the parent categories, and the top-level ones.
func ParentFilter(c *models.Category) *table.SelectFilter {
	//#region tables/filters/select-filter-5
	return table.NewRelationshipSelectFilter(&c.Parent, "name").
		Label("Parent").
		EmptyOption().
		EmptyOptionLabel("Top level")
	//#endregion tables/filters/select-filter-5
}

// OpenFilter opens the orders on those still to ship.
func OpenFilter(o *models.Order) *table.SelectFilter {
	//#region tables/filters/select-filter-6
	return table.NewSelectFilter(&o.Status).
		EnumOptions(models.OrderStatuses...).
		Multiple().
		Default([]models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing})
	//#endregion tables/filters/select-filter-6
}

// CustomerFilter searches the customers, its first ones loaded with the
// list.
func CustomerFilter(o *models.Order) *table.SelectFilter {
	//#region tables/filters/select-filter-7
	return table.NewRelationshipSelectFilter(&o.Customer, "name").
		Searchable().
		Preload()
	//#endregion tables/filters/select-filter-7
}

// ShelfFilter offers the categories under another.
func ShelfFilter(p *models.Product) *table.SelectFilter {
	//#region tables/filters/select-filter-8
	return table.NewRelationshipSelectFilter(&p.Category, "name").
		Label("Shelf").
		QueryFunc(func(_ context.Context, query *model.Builder[models.Category], _ *models.User) *model.Builder[models.Category] {
			return query.WhereNotNull("parent_id")
		})
	//#endregion tables/filters/select-filter-8
}

// CustomerCountryFilter keeps the orders of the customers who live in the
// chosen countries, among those that customers live in.
func CustomerCountryFilter() *table.QuerySelectFilter {
	//#region tables/filters/select-filter-customer-country
	return table.NewQuerySelectFilter("customer_country").
		Label("Customer’s country").
		Multiple().
		SearchResultsFunc(countriesMatching).
		OptionLabelsFunc(countryLabels).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ *models.User, countries []string) *model.Builder[models.Order] {
			customers := model.Query[models.Customer]().WhereIn("country", countries).Select("id")
			return query.WhereIn("customer_id", customers)
		})
	//#endregion tables/filters/select-filter-customer-country
}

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

// LabelledCustomerFilter names each customer with their address.
func LabelledCustomerFilter(o *models.Order) *table.SelectFilter {
	//#region tables/filters/select-filter-9
	return table.NewRelationshipSelectFilter(&o.Customer, "name").
		Searchable().
		OptionLabelFunc(func(_ context.Context, customer *models.Customer) string {
			return fmt.Sprintf("%s (%s)", customer.Name, customer.Email)
		})
	//#endregion tables/filters/select-filter-9
}
