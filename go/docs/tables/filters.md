# Filters

Narrow a table by a choice, a date, a yes or no question or a condition you write.

## Introduction

Filters let your team narrow a [table](index.md) without typing a search. Pass them to the `Filters` method, in the order you want them to appear:

```go title="admin/orders.go" preview="The open Filters panel over a list of orders, with a Status select on All, empty From and To dates under Placed, and an Apply button."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders narrows the list by status and by the day placed.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Filters(
				table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
				table.NewDateFilter(&o.PlacedAt).Label("Placed"),
			)
		})
}

```

By default, Halogen names each filter after its column. You may choose another name using `Label`, as the date filter does.

Each active filter appears above the table as a chip. Your team may click a chip to change its filter, or remove it with the button at its end. **Add filter** after the last chip turns on another one. These changes apply at once.

The filters are part of the URL, so your team may share a filtered table as a link. If a link holds a filter that Halogen can't read, the table opens without it and names it in a notice.

If a policy hides a column from a user, its filters are hidden too.

This page covers four kinds of filters. There is also a [query builder](query-builder.md) for rules that your team combines, and a filter for [deleted records](../resources/deleting-records.md).

## Select filter

A select filter keeps the records with the chosen value. Pass the choices to the `Options` method:

```go title="admin/orders.go" preview="An open Status filter offering All, Waiting for payment and Being packed."

// StageFilter offers two of the orders' statuses, in the team's words.
func StageFilter(o *models.Order) *table.SelectFilter {
	return table.NewSelectFilter(&o.Status).Options(
		form.Option(string(models.OrderStatusPending), "Waiting for payment"),
		form.Option(string(models.OrderStatusProcessing), "Being packed"),
	)
}

```

If the column holds an [enum](../resources/enums.md), use `EnumOptions` to offer its values with their labels:

```go title="admin/orders.go"

// AnyStage offers every status, by its label.
func AnyStage(o *models.Order) *table.SelectFilter {
	return table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...)
}

```

A filter with more than seven choices gets a search box. To always show one, use `Searchable`.

### Choosing several values

You may let your team pick more than one value using `Multiple`. The table then keeps the records that match any of them:

```go title="admin/products.go" preview="An open Status filter with checkboxes for Draft, Active and Archived."

// StatusFilter offers every product status, any of several.
func StatusFilter(p *models.Product) *table.SelectFilter {
	return table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...).Multiple()
}

```

### Changing the placeholder

Until someone chooses a value, the filter shows **All**. You may show another text using `Placeholder`:

```go title="admin/products.go" preview="A Status filter showing Any status."

// PromptedStatus words the choice that clears the filter.
func PromptedStatus(p *models.Product) *table.SelectFilter {
	return table.NewSelectFilter(&p.Status).
		EnumOptions(models.ProductStatuses...).
		Placeholder("Any status")
}

```

### Finding records with no value

Some customers have no region. To let your team find them, use `EmptyOption`. The choice is called **None** unless you set `EmptyOptionLabel`:

```go title="admin/customers.go" preview="An open Region filter offering All, No region, California, New York and Texas."

// RegionFilter also finds the customers without a region.
func RegionFilter(c *models.Customer) *table.SelectFilter {
	return table.NewSelectFilter(&c.Region).
		Options(form.Option("CA", "California"), form.Option("NY", "New York"), form.Option("TX", "Texas")).
		EmptyOption().
		EmptyOptionLabel("No region")
}

```

This works on a column or a relationship, as long as the filter takes one value.

### Loading the choices

If the choices come from your database, use `OptionsFunc`. The function receives the user and runs on each visit:

```go title="admin/orders.go"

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

```

Use only one of `Options`, `EnumOptions` and `OptionsFunc` on a filter.

:::warning
The choices don't limit what a user may read, because a URL can hold a value that isn't among them. Set that limit in your [resource's scope](../resources/index.md).
:::

## Filtering by a related record

You may filter by a belongs-to relationship, such as an order's customer. Pass the relationship and the field that names each record to `table.NewRelationshipSelectFilter`:

```go title="admin/orders.go" preview="A Customer filter showing All."

// CustomerFilter offers the customers by name.
func CustomerFilter(o *models.Order) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&o.Customer, &o.Customer.Name)
}

```

The panel needs a resource for the related model. The filter offers the records that this resource shows the user, and none if they can't open its list.

The filter loads up to 50 records with the page. If there are more, your team may search the rest by typing. To search a shorter list too, use `Searchable`. It loads no records at first unless you add the `Preload` method:

```go title="admin/orders.go"

// PreloadedCustomers searches the customers, its first ones loaded with the list.
func PreloadedCustomers(o *models.Order) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&o.Customer, &o.Customer.Name).Searchable().Preload()
}

```

### Choosing which records to offer

You may narrow the related records using `Scope`. In this example, the filter only offers categories that sit under another one:

```go title="admin/products.go"

// ShelfFilter offers the categories under another.
func ShelfFilter(p *models.Product) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&p.Category, &p.Category.Name).
		Scope(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
			return query.WhereNotNull("parent_id")
		})
}

```

If the URL names a record that you left out, the table shows no results.

### Changing the label of each record

If two customers share a name, you may add their email address using `OptionLabelFunc`:

```go title="admin/orders.go"

// LabelledCustomerFilter names each customer with their address.
func LabelledCustomerFilter(o *models.Order) *table.SelectFilter {
	return table.NewRelationshipSelectFilter(&o.Customer, &o.Customer.Name).
		OptionLabelFunc(func(_ context.Context, customer *models.Customer) string {
			return fmt.Sprintf("%s (%s)", customer.Name, customer.Email)
		})
}

```

The filter still searches the field you named, which is the customer's name here.

## Filtering by a value elsewhere

Sometimes you want to filter by a detail of a related record, not by the record itself. For example, you may filter orders by the country their customer lives in. Give the filter a name using `table.NewQuerySelectFilter`, then write the query in the `QueryFunc` method:

```go title="admin/orders.go"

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

```

If you know the choices, pass them to `Options` as usual. Here, two functions supply them. The one in `SearchResultsFunc` finds the choices as the user types. The one in `OptionLabelsFunc` finds the label of a value that is already chosen:

```go title="admin/orders.go"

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

```

A search needs both functions. If the second one has no label for a value, Halogen ignores the value.

## Ternary filter

A ternary filter asks a yes or no question. On a boolean column, **Yes** keeps the records that are true:

```go title="admin/products.go" preview="An open Featured filter offering All, Yes and No."

// Featured offers the products on the home page, or the others.
func Featured(p *models.Product) *table.TernaryFilter {
	return table.NewTernaryFilter(&p.Featured)
}

```

On any other column that may be empty, **Yes** keeps the records that have a value. You may give each answer a better name using `Placeholder`, `TrueLabel` and `FalseLabel`:

```go title="admin/orders.go" preview="An open Shipped filter offering Shipped or not, Shipped and Not shipped yet."

// Shipped offers the shipped orders, or those that wait for the carrier.
func Shipped(o *models.Order) *table.TernaryFilter {
	return table.NewTernaryFilter(&o.ShippedAt).
		Label("Shipped").
		Placeholder("Shipped or not").
		TrueLabel("Shipped").
		FalseLabel("Not shipped yet")
}

```

### Asking about other records

If no column holds the answer, give the filter a name using `table.NewQueryTernaryFilter`. Then write the query for both answers in the `QueryFunc` method. This one asks whether a customer has ordered anything:

```go title="admin/customers.go"

// HasOrdered keeps the customers with an order, or for no, those without any.
func HasOrdered() *table.TernaryFilter {
	return table.NewQueryTernaryFilter("has_orders").Label("Has ordered").QueryFunc(hasOrders)
}

func hasOrders(_ context.Context, query *model.Builder[models.Customer], _ *models.User, value bool) (*model.Builder[models.Customer], error) {
	if value {
		return query.Has("orders"), nil
	}

	return query.DoesntHave("orders"), nil
}

```

## Date filter

A date filter keeps the records between two days:

```go title="admin/orders.go" preview="A Placed filter with empty From and To dates."

// PlacedDays narrows the orders to a range of days they were placed in.
func PlacedDays(o *models.Order) *table.DateFilter {
	return table.NewDateFilter(&o.PlacedAt).Label("Placed")
}

```

Both days are included, and your team may leave either one empty.

The calendar also lists ranges that move with today, such as **Last 7 days**, **This week** and **Before today**. The URL and a saved view keep the range by its name, as in `filter[placed_at]=last_7_days`, so they show the last seven days whenever your team opens them. A week starts on the same day as in the calendar, which your panel's [number and date format](../panels/languages.md#write-numbers-in-the-readers-locale) decides. The [HTTP API](../ai-and-api/http-api.md) and AI take the same names.

If the column holds a time, you may let your team choose the hour and minute too, using `Time`. An end time of 17:30 includes that whole minute:

```go title="admin/orders.go" preview="A Placed filter with a date and a time for both From and To."

// PlacedFilter narrows the orders to a range of minutes they were placed in.
func PlacedFilter(o *models.Order) *table.DateFilter {
	return table.NewDateFilter(&o.PlacedAt).Label("Placed").Time()
}

```

Days start and end in the user's time zone. To set it for the panel, use `Timezone` or `TimezoneFunc`, as described under [time zones](../panels/languages.md#time-zones).

## Query filter

A query filter is a checkbox for a condition you write. Give it a name and a function that narrows the query:

```go title="admin/products.go" preview="An unchecked Low stock checkbox in the Filters panel."

// LowStock keeps the products to reorder, below 10 units.
func LowStock() *table.QueryFilter {
	return table.NewQueryFilter("low_stock").
		Label("Low stock").
		Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
			return query.WhereLt("stock", 10)
		})
}

```

To show a switch in place of the checkbox, add `Toggle`:

```go title="admin/products.go" preview="A Low stock switch turned off in the Filters panel."

// LowStockToggle shows a switch in place of the checkbox.
func LowStockToggle() *table.QueryFilter {
	return table.NewQueryFilter("low_stock").
		Label("Low stock").
		Toggle().
		Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
			return query.WhereLt("stock", 10)
		})
}

```

### Asking for several values

If your condition needs more than a checkbox, you may give the filter a form. First, write a struct for its values:

```go title="admin/products.go"

// PriceRange is the cheapest and the dearest price a customer asked about,
// in dollars.
type PriceRange struct {
	Min *numeric.Decimal `json:"min"`
	Max *numeric.Decimal `json:"max"`
}

```

Then, pass the form to `table.NewFormQueryFilter` and use its values in your query:

```go title="admin/products.go" preview="A Price filter with From and To inputs, each with a dollar sign."

// PriceFilter keeps the products within a range of prices, either end of
// which may be open.
func PriceFilter() *table.FormQueryFilter[PriceRange] {
	return table.NewFormQueryFilter("price", func(r *PriceRange) *form.Form {
		return form.New(
			form.NewTextInput(&r.Min).Label("From").Prefix("$"),
			form.NewTextInput(&r.Max).Label("To").Prefix("$"),
		).Columns(2)
	}).Label("Price").QueryFunc(price)
}

func price(_ context.Context, query *model.Builder[models.Product], _ *models.User, r *PriceRange) (*model.Builder[models.Product], error) {
	if r.Min != nil {
		query = query.WhereGe("price", *r.Min)
	}
	if r.Max != nil {
		query = query.WhereLe("price", *r.Max)
	}

	return query, nil
}

```

The form checks its values like any other [form](../forms/validation.md). If one of them isn't valid, the filter does nothing.

A filter only narrows the list, so its form can't upload a file or change a field with `AfterStateUpdated`.

If only some users may filter by a field, use `VisibleFor` on it. For everyone else, the filter ignores the field's value, even in a link. You may read more under [who may see a field](../forms/fields.md#deciding-who-may-see-or-change-a-field).

### Choosing a record in the form

Sometimes a filter needs a record and a few other values together. For example, your team may look for the large orders of one customer. Give the struct a value for the record's key:

```go title="admin/orders.go"

// CustomerOrders is the customer whose orders to find, and the least that
// each came to, in dollars.
type CustomerOrders struct {
	CustomerID *int64           `json:"customer_id"`
	Customer   *models.Customer `json:"customer,omitzero" model:"belongs_to"`
	MinTotal   *numeric.Decimal `json:"min_total"`
}

```

Then add a [relationship select](../forms/relationship-select.md) to the form:

```go title="admin/orders.go" preview="An Orders of a customer filter with a Customer select and a Total from input with a dollar sign."

// CustomerOrdersFilter keeps the orders of one customer.
func CustomerOrdersFilter() *table.FormQueryFilter[CustomerOrders] {
	return table.NewFormQueryFilter("orders_of", func(o *CustomerOrders) *form.Form {
		return form.New(
			form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer"),
			form.NewTextInput(&o.MinTotal).Label("Total from").Prefix("$"),
		).Columns(2)
	}).Label("Orders of a customer").QueryFunc(customerOrders)
}

func customerOrders(_ context.Context, query *model.Builder[models.Order], _ *models.User, o *CustomerOrders) (*model.Builder[models.Order], error) {
	if o.CustomerID != nil {
		query = query.WhereEq("customer_id", *o.CustomerID)
	}
	if o.MinTotal != nil {
		query = query.WhereGe("total", *o.MinTotal)
	}

	return query, nil
}

```

The select searches on the server as it does in any form. It offers the records that the customers' resource shows the user, and none if they can't open its list. If the URL names a record that the select doesn't offer, the filter does nothing.

You may limit or label the records with the select's own methods, such as `Scope` and `OptionLabelFunc`. A select in a filter can't create a record or open a table to choose from.

### Describing the active filter

By default, only the filter's label appears above the table. To show the chosen values, use `IndicatorsFunc`. It returns a list of labels, each made with `table.NewIndicator`:

```go title="admin/products.go" preview="The labels From $50 and Up to $200 above the table, each with a remove button."

// PriceChips shows each end of the range as a chip of its own.
func PriceChips() *table.FormQueryFilter[PriceRange] {
	return PriceFilter().IndicatorsFunc(func(_ context.Context, r *PriceRange) []*table.Indicator {
		var chips []*table.Indicator
		if r.Min != nil {
			chips = append(chips, table.NewIndicator("From $"+r.Min.String()).Removing(&r.Min))
		}
		if r.Max != nil {
			chips = append(chips, table.NewIndicator("Up to $"+r.Max.String()).Removing(&r.Max))
		}

		return chips
	})
}

```

Here, each price gets its own label. A label has no remove button unless you add one. Pass `Removing` the name of the value that the button clears, so your team may clear one price and keep the other.

To clear the whole filter with one button, use `Removable` instead:

```go title="admin/products.go" preview="One label, In the price range, with a remove button above the table."

// PriceChip shows one chip, which clears the whole range.
func PriceChip() *table.FormQueryFilter[PriceRange] {
	return PriceFilter().IndicatorsFunc(func(context.Context, *PriceRange) []*table.Indicator {
		return []*table.Indicator{table.NewIndicator("In the price range").Removable()}
	})
}

```

## Setting default values

A table may open with some of its filters already on. Pass the values to the `Default` method of a select filter:

```go title="admin/orders.go" preview="Orders 10264 and 10265 under an active filter reading Status: Pending, Processing."

// OpenFilter opens the orders on those still to ship.
func OpenFilter(o *models.Order) *table.SelectFilter {
	return table.NewSelectFilter(&o.Status).
		EnumOptions(models.OrderStatuses...).
		Multiple().
		Default([]models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing})
}

```

A ternary filter takes `true` for yes or `false` for no:

```go title="admin/products.go"

// OpenOnFeatured opens the list on the products on the home page.
func OpenOnFeatured(p *models.Product) *table.TernaryFilter {
	return table.NewTernaryFilter(&p.Featured).Default(true)
}

```

A date filter takes a `schema.DateRange`, such as the last seven days:

```go title="admin/orders.go"

// OpenOnLastWeek opens the list on the orders of the last seven days.
func OpenOnLastWeek(o *models.Order) *table.DateFilter {
	return table.NewDateFilter(&o.PlacedAt).Label("Placed").Default(schema.DateRangeLast7Days)
}

```

On a query filter, `Default` takes no value and checks the box:

```go title="admin/orders.go" preview="Orders 10264 and 10265 under an active To ship filter."

// ToShip opens the list on the orders still to ship.
func ToShip() *table.QueryFilter {
	return table.NewQueryFilter("open").
		Label("To ship").
		Default().
		Scope(func(query *model.Builder[models.Order]) *model.Builder[models.Order] {
			return query.WhereIn("status", []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing})
		})
}

```

Defaults apply while the URL sets none of the table's filters. Your team may still clear them.

## Using a column twice

If two filters use the same column, they need different names in the URL. You may set one using `Name`:

```go title="admin/orders.go"

// ShippedTwice filters one column in two ways.
func ShippedTwice(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewTernaryFilter(&o.ShippedAt).Name("shipped").Label("Shipped"),
		table.NewDateFilter(&o.ShippedAt).Label("Shipped on"),
	)
}

```

## Keeping a filter in view

If your table has many filters, use `AlwaysVisible` on the ones your team needs most. The others wait under **Add filter** until someone adds them or a link turns them on:

```go title="admin/orders.go" preview="The Filters panel with only a Status select and an Add filter button."

// StatusFirst keeps the status in view and offers the other filters on request.
func StatusFirst(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...).AlwaysVisible(),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	)
}

```

## Changing where filters appear

By default, the filters open in a small panel under the **Filters** button. If they need more room, you may open them in a modal using `FiltersLayout`:

```go title="admin/orders.go" preview="A Filters modal with a Status select, From and To dates under Placed, and a Shipped select."

// InModal opens the filters in a modal.
func InModal(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutModal)
}

```

You may also keep them on the page, above, below or on either side of the table:

```go title="admin/orders.go"

// OrdersTable puts the filters beside the orders.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutBeforeContentCollapsible)
}

```

These are the layouts, each a value of the `schema.FiltersLayout` type:

| Place | In code |
|---|---|
| Panel under the button | `FiltersLayoutDropdown` |
| Modal | `FiltersLayoutModal` |
| Above the table | `FiltersLayoutAboveContent`, `FiltersLayoutAboveContentCollapsible` |
| Below the table | `FiltersLayoutBelowContent` |
| Before the table | `FiltersLayoutBeforeContent`, `FiltersLayoutBeforeContentCollapsible` |
| After the table | `FiltersLayoutAfterContent`, `FiltersLayoutAfterContentCollapsible` |

Filters before or after the table stay in view while the page scrolls. A collapsible layout has a button that hides the filters.

When the table has little room, every layout goes back to the **Filters** button. On a phone, the button opens a sheet at the bottom of the screen.

### Putting a filter beside the search

If your team uses a filter all day, you may give it a button of its own next to the search using `Promoted`:

```go title="admin/orders.go" preview="A Status button between the search and the Filters button."

// StatusInReach puts the status beside the search.
func StatusInReach(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...).Promoted(),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	)
}

```

It works at once, and the button shows the chosen value. The filter also stays under **Filters** with the others, where your team finds it when the table is narrow. If you promote every filter, the **Filters** button only appears then.

Keep it to the few filters that your team needs most, since more than three take a row of their own under the search. A layout that shows the filters on the page has no use for `Promoted`, so nothing changes there.

### Waiting for the Apply button

In a panel, a modal or a phone's sheet, the filters wait until the user presses **Apply**. To filter as soon as something changes, use `WithoutDeferredFilters`:

```go title="admin/orders.go" preview="The Filters panel with Status and Placed and no Apply button."

// Immediate applies each filter as it changes.
func Immediate(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
	).WithoutDeferredFilters()
}

```

Filters that stay on the page do the opposite and work immediately. If your query is slow, you may add the button there using `DeferFilters`:

```go title="admin/orders.go"

// Deferred applies the filters above the table together.
func Deferred(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutAboveContent).DeferFilters()
}

```

### Arranging filters in columns

By default, filters use up to four columns when there is room. To set the number yourself, use `FiltersFormColumns`:

```go title="admin/orders.go"

// ThreeColumns lines the filters up in three columns.
func ThreeColumns(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutAboveContent).FiltersFormColumns(3)
}

```

You may also change the number with the width of the form, using `ResponsiveFiltersFormColumns`:

```go title="admin/orders.go"

// Responsive adds columns as the space above the table grows.
func Responsive(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutAboveContent).ResponsiveFiltersFormColumns(schema.Responsive[int]{
		Default: new(1),
		At:      map[schema.ContainerSize]int{schema.ContainerSizeSM: 2, schema.ContainerSizeLG: 3},
	})
}

```

### Changing the size

You may set the width of the panel or modal using `FiltersFormWidth`. To make the filters scroll past a certain height, use `FiltersFormMaxHeight`:

```go title="admin/orders.go" preview="A wider Filters modal with Status and Placed side by side and Shipped below them."

// Modal lets the filters scroll within the window.
func Modal(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutModal).
		FiltersFormWidth(schema.Width3XL).
		FiltersFormMaxHeight("70vh")
}

```

The height is a positive number with a unit: `px`, `rem`, `em`, `vh`, `dvh` or `svh`.

### Grouping filters

You may arrange your filters in grids and sections using `FiltersFormSchema`. Give a grid its number of columns and a section its heading. Then list the names of the filters that go inside using the `Filters` method:

```go title="admin/products.go" preview="A Filters modal with Status beside Featured, above a Store page section holding On sale and Has a manual."

// Inventory gathers the store page's filters in a section.
func Inventory(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).Filters(
		table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
		table.NewTernaryFilter(&p.Featured),
		table.NewTernaryFilter(&p.SalePrice).Label("On sale"),
		table.NewTernaryFilter(&p.Manual).Label("Has a manual"),
	).FiltersLayout(schema.FiltersLayoutModal).FiltersFormSchema(
		table.NewFiltersGrid(2).Filters("status", "featured"),
		table.NewFiltersSection("Store page").
			Description("What customers see beside the photos.").
			Columns(2).
			Collapsible().
			Filters("sale_price", "manual"),
	)
}

```

A section may have a `Description` and its own `Columns`. If you add `Collapsible`, your team can fold it.

Filters that you don't name come after the groups. If you name one twice or misspell it, the panel won't start.

To change the number of columns with the width, use `NewResponsiveFiltersGrid` for a grid or `ResponsiveColumns` on a section.

## Available methods

These methods go on a filter:

| Option | Method | Does |
|---|---|---|
| Label | `Label` | Change the filter's name. |
| URL name | `Name` | Tell two filters on one column apart. |
| In view | `AlwaysVisible` | Keep the filter in view and move others under **Add filter**. |
| Beside the search | `Promoted` | Give the filter a button of its own. |
| Default | `Default` | Turn the filter on when the table opens. |
| Choices | `Options`, `EnumOptions`, `OptionsFunc` | List the choices of a select filter or load them. |
| Several values | `Multiple` | Let your team choose more than one value. |
| Placeholder | `Placeholder` | Change the text of the choice that clears the filter. |
| No value | `EmptyOption`, `EmptyOptionLabel` | Offer the records without a value, under a label. |
| Relationship | `NewRelationshipSelectFilter` | Filter by a related record. |
| Searching choices | `Searchable`, `Preload` | Search the choices and load the first ones with the page. |
| Record labels | `OptionLabelFunc` | Write the label of each related record. |
| Your own select | `NewQuerySelectFilter` | Offer choices for a query you write. |
| Found choices | `SearchResultsFunc`, `OptionLabelsFunc` | Find choices as the user types and label the chosen ones. |
| Answers | `TrueLabel`, `FalseLabel` | Rename **Yes** and **No** in a ternary filter. |
| Your own question | `NewQueryTernaryFilter` | Ask a yes or no question with a query you write. |
| Time | `Time` | Add hours and minutes to a date filter. |
| Ranges | `schema.DateRange` | Name the range that a date filter opens on. |
| Query | `Scope`, `QueryFunc` | Write the query, or narrow the related records on offer. |
| Switch | `Toggle` | Show a switch in place of a checkbox. |
| Form | `NewFormQueryFilter` | Give a query filter several inputs. |
| Record in a form | `NewSelect`, `Relationship` | Choose a related record beside the form's other inputs. |
| Active labels | `IndicatorsFunc`, `NewIndicator` | Describe the chosen values above the table. |
| Removing a label | `Removable`, `Removing` | Add a button that clears the whole filter or one of its values. |

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Filters | `Filters` | Add filters to the table. |
| Layout | `FiltersLayout` | Choose where the filters appear. |
| Apply button | `DeferFilters`, `WithoutDeferredFilters` | Wait for **Apply** or filter at once. |
| Columns | `FiltersFormColumns`, `ResponsiveFiltersFormColumns` | Set the number of columns. |
| Size | `FiltersFormWidth`, `FiltersFormMaxHeight` | Set the width and the height at which filters scroll. |
| Groups | `FiltersFormSchema`, `NewFiltersGrid`, `NewResponsiveFiltersGrid`, `NewFiltersSection` | Arrange the filters in grids and sections. |
| Inside a group | `Filters` | List the filters of a grid or a section by name. |
| Section | `Description`, `Columns`, `ResponsiveColumns`, `Collapsible` | Explain a section, set its columns or let it fold. |
