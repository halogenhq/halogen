# Global Search

Let your team find a record from any page by typing part of its name in the command palette.

## Introduction

Global search finds a record from any page of the panel. Your team opens the [command palette](../panels/command-palette.md) with `Cmd+K` or `Ctrl+K`, types part of a customer's name and opens the customer. The results are grouped by resource.

If `make:halogen-resource` finds a text column that names the records, the resource it writes searches that column. For any other resource, choose the columns to search, using `GloballySearchableAttributes`:

```go title="admin/customers.go"
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the shop's customers, whom the list searches by name and the
// command palette by name or email.
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		GloballySearchableAttributes(func(c *models.Customer) []any { return []any{&c.Name, &c.Email} }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

```

Each result shows the record's title, which comes from `RecordTitleAttribute`. It opens the page that the record's row in the list opens: the Edit page, or the View page if the user may only view the record. If a resource has neither page, its records are results once you give them [a link of your own](#changing-the-title-and-link).

Users only find records they could reach from the list. They need permission to list the resource, and to view or update the record. The [resource's scope](../users/authorization.md) applies too.

## Choosing what to search

### Searching a related record

Your team may know the customer's name but not the order number. To search a column of a related record, point at it through the relationship:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, which the command palette finds by their
// number or by their customer's name.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		GloballySearchableAttributes(func(o *models.Order) []any {
			return []any{
				&o.Number,
				&o.Customer.Name,
			}
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable()).
				Filters(table.NewRelationshipSelectFilter(&o.Customer, &o.Customer.Name))
		})
}

```

Typing "Olivia" then finds both the customer and her orders. This only works for a `belongs_to` relationship. The related column must hold text.

If the table hides a column from some users, global search doesn't look in that column for them. Otherwise, a search could reveal the hidden value.

### Matching the whole phrase

By default, Halogen splits the search into words, and a record must match every word. "headphones black" finds "Black wireless headphones". The words may even match different columns. The other [search settings](../tables/searching.md) of the table apply here too.

If the exact phrase matters, turn this off using `WithoutSplitGlobalSearchTerms`:

```go title="admin/products.go"
GloballySearchableAttributes(func(p *models.Product) []any { return []any{&p.Name, &p.SKU} }).
WithoutSplitGlobalSearchTerms().
```

To change the default for every resource, call `WithoutSplitGlobalSearchTerms` on the panel. A resource can turn splitting back on using `SplitGlobalSearchTerms`.

## Changing the results

### Adding details

Two orders can look alike in a list of numbers. You may show a few values below each title using the `GlobalSearchResultDetailsFunc` method. If a value comes from a relationship, load it with the results in `ModifyGlobalSearchQueryFunc`:

```go title="admin/orders.go"
ModifyGlobalSearchQueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ string) (*model.Builder[models.Order], error) {
	return query.With("customer"), nil
}).
GlobalSearchResultDetailsFunc(func(_ context.Context, o *models.Order) []halogen.GlobalSearchDetail {
	return []halogen.GlobalSearchDetail{
		{Label: "Customer", Value: o.Customer.Name},
		{Label: "Total", Value: "$" + o.Total.String()},
	}
}).
```

:::warning
Everyone who finds the order sees these details. Leave out a value that only some of them may read.
:::

### Changing the title and link

You may build the title yourself using `GlobalSearchResultTitleFunc`, and open another page using `GlobalSearchResultURLFunc`. In this example, an order opens in the filtered list, where your team has the row's buttons:

```go title="admin/orders.go"
GlobalSearchResultTitleFunc(func(_ context.Context, o *models.Order) string {
	return "Order #" + o.Number
}).
GlobalSearchResultURLFunc(func(_ context.Context, o *models.Order) (string, error) {
	return "/admin/orders?search=" + url.QueryEscape(o.Number), nil
}).
```

If you return no link for a record, its result opens the record's own page. A record without a page is then left out.

A link must use `http`, `https`, `mailto` or `tel`, or be a path in your application. Any other kind could run code in the browser, so Halogen drops the result.

### Adding more links

You may offer other links beside a result using the `GlobalSearchResultActionsFunc` method. This example writes to the customer, or opens their orders in another tab with the customer filter [from above](#searching-a-related-record):

```go title="admin/customers.go"
GlobalSearchResultActionsFunc(func(_ context.Context, c *models.Customer) ([]halogen.GlobalSearchAction, error) {
	return []halogen.GlobalSearchAction{
		{Name: "email", Label: "Email", URL: "mailto:" + c.Email},
		{
			Name:            "orders",
			Label:           "Orders",
			URL:             "/admin/orders?filter[customer]=" + strconv.FormatInt(c.ID, 10),
			OpenURLInNewTab: true,
		},
	}, nil
}).
```

Each link needs a name, a label and a URL. Set `OpenURLInNewTab` to keep the current page open. If a user may not follow a link, leave it out of the slice.

If a link's address isn't allowed, Halogen drops that link and keeps the result.

### Limiting and ordering the results

By default, each resource shows up to ten results. You may change this using `GlobalSearchResultsLimit`, which takes at least one. To order the groups, use `GlobalSearchSort`. Smaller numbers come first:

```go title="admin/orders.go"
GlobalSearchResultsLimit(5).
GlobalSearchSort(1).
```

### Finding the closest record first

By default, the records with the highest primary keys come first inside a group. In a [full-text search](../tables/searching.md), the best matches come before them. If your team types whole order numbers, put the closest records first using `RankGlobalSearchResults`:

```go title="admin/orders.go"
RankGlobalSearchResults().
```

For the search "INV-10", the group then has this order:

1. A record that has exactly "INV-10" in one of the searched columns.
2. A record with a searched column that starts with it, such as "INV-1042".
3. The other matches.

To find the closest records, the database compares every match of the search, so a common word takes longer in a large table.

If you sort the query yourself in `ModifyGlobalSearchQueryFunc`, your order comes before the closest match.

:::warning
To compare the matches, the database reads all of them. Without this option, it stops once the group is full. The larger the table and the shorter the search, the longer it takes: a single letter matches almost every record. On PostgreSQL, add a [trigram index](../tables/searching.md#trigram) to each searched column. It helps most with longer searches.
:::

### Opening every match in the list

If a resource has more matches than its limit, its group ends with a link such as **All results in Customers**. It opens the list with the same search.

The list must show the same records as the search, so the link only appears if the list:

- searches the same columns, without a search function of your own.
- splits the search into words the same way.
- has no tabs, or has a tab that keeps every record. The link opens that tab.

If the table has [filters with a default](../tables/filters.md#setting-default-values), the link opens the list without them. A [nested resource](nested-resources.md) has no link, because its list shows the records of one parent.

## Including nested records

Global search also finds the records of a [nested resource](nested-resources.md), so your team doesn't have to open the parent first. Name the parent in the details, since "Desk lamp" alone doesn't say which order it's in:

```go title="admin/order_items.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderItems is the lines of an order, which the palette finds by their
// product's name and titles with it.
func OrderItems(orders *Resource[models.Order]) *Resource[models.OrderItem] {
	return panels.NewResource[models.OrderItem]().
		ParentResource(orders, func(i *models.OrderItem) **models.Order { return &i.Order }).
		NavigationLabel("Items").
		Policy(Policy[models.OrderItem]{
			ViewAny: policies.ViewAnyOrderItems,
			Create:  policies.CreateOrderItem,
			Update:  policies.UpdateOrderItem,
			Delete:  policies.DeleteOrderItem,
		}).
		GloballySearchableAttributes(func(i *models.OrderItem) []any {
			return []any{
				&i.Product.Name,
			}
		}).
		ModifyGlobalSearchQueryFunc(func(_ context.Context, query *model.Builder[models.OrderItem], _ string) (*model.Builder[models.OrderItem], error) {
			return query.With("product"), nil
		}).
		GlobalSearchResultTitleFunc(func(_ context.Context, i *models.OrderItem) string { return i.Product.Name }).
		GlobalSearchResultDetailsFunc(func(_ context.Context, i *models.OrderItem) []halogen.GlobalSearchDetail {
			return []halogen.GlobalSearchDetail{{Label: "Order", Value: "#" + i.Order.Number}}
		}).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(form.NewTextInput(&i.Quantity).Required().MinValue(1))
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(table.NewTextColumn(&i.Product.Name).Label("Product"))
		})
}

```

Users only find an item if they can reach its order. The link opens the item under that order.

## Searching your own sources

You may add results that don't come from a resource, such as the pages of your team's handbook. Write a `GlobalSearchProvider` that names the group and returns its results in order:

```go title="admin/search/handbook.go"
import (
	"context"
	"strings"

	"halogenhq.dev/halogen"

	"shop/models"
)

// Handbook is the pages of the team's handbook, which lives on its own site.
type Handbook struct{}

var pages = []halogen.GlobalSearchResult{
	{Title: "Packing fragile orders", URL: "https://handbook.example.com/packing"},
	{Title: "Refunds and returns", URL: "https://handbook.example.com/refunds"},
	{Title: "Shipping rates", URL: "https://handbook.example.com/shipping"},
}

// ID names the handbook's group among the panel's providers.
func (Handbook) ID() string { return "handbook" }

// Label heads the handbook's group in the palette.
func (Handbook) Label(context.Context) string { return "Handbook" }

// Results returns the pages whose title holds search, in the handbook's
// order.
func (Handbook) Results(_ context.Context, _ *models.User, search string) ([]halogen.GlobalSearchResult, error) {
	search = strings.ToLower(search)
	var found []halogen.GlobalSearchResult
	for _, page := range pages {
		if strings.Contains(strings.ToLower(page.Title), search) {
			found = append(found, page)
		}
	}

	return found, nil
}

```

The `ID` must be unique in the panel and written in kebab case. Add the provider to the panel using the `GlobalSearchProviders` method:

```go title="admin/panel.go"
GlobalSearchProviders(search.Handbook{})
```

:::warning
Halogen can't check who may read a provider's results. If some are private, check the user before you return them.
:::

If a result or one of its links has an address that isn't allowed, Halogen drops the whole result and reports it.

These groups come after those of the resources. A search has two seconds in total. If a source takes longer, Halogen leaves out its group and writes a line to the log.

## Configuring the palette's search

The palette waits half a second after the last key before it searches. You may change this using `GlobalSearchDebounce`, up to five seconds. You may also choose the shortcuts that open the palette using `GlobalSearchKeyBindings`:

```go title="admin/panel.go"
GlobalSearchDebounce(300*time.Millisecond).
GlobalSearchKeyBindings("mod+k", "mod+/")
```

`mod` is `Cmd` on a Mac and `Ctrl` elsewhere. Your list replaces the default shortcut and needs at least one entry.

Halogen searches for the first 1,000 characters. Each user may send 60 searches per minute.

### Turning search off

If the palette should only list pages and commands, turn off the search for records using the `WithoutGlobalSearch` method:

```go title="admin/panel.go"
WithoutGlobalSearch()
```

A panel with a provider needs its search. If you keep both calls, the panel doesn't start.

## Testing global search

A test can check that a member of the team finds a record and that its link is right:

```go title="tests/search_test.go"

func TestTheTeamFindsAnOrderByItsCustomer(t *testing.T) {
	client := start(t)
	staff := client.Create(factories.User.State(factories.Staff))
	olivia := client.Create(factories.Customer, func(c *models.Customer) { c.Name = "Olivia Martin" })
	order := client.Create(factories.Order.For(olivia))

	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(client.ActingAs(&staff).Client, "/admin", "olivia"))

	halogentest.AssertGlobalSearchResultURL(t, groups, "customers",
		"http://example.com/admin/customers/"+strconv.FormatInt(olivia.ID, 10)+"/edit")
	halogentest.AssertGlobalSearchResultURL(t, groups, "orders",
		"http://example.com/admin/orders/"+order.Number+"/edit")
}

```

If some records are private, also test that a user without access doesn't find them.

## Available methods

These methods decide what the palette finds and how it shows each result.

| Option | Method | Does |
|---|---|---|
| Columns | `GloballySearchableAttributes` | Choose the columns to search. |
| Related columns | `&o.Customer.Name` | Search a column of a related record. |
| Words | `SplitGlobalSearchTerms`, `WithoutSplitGlobalSearchTerms` | Match each word or the whole phrase. |
| Query | `ModifyGlobalSearchQueryFunc` | Load relationships or change the order. |
| Title | `GlobalSearchResultTitleFunc` | Build the title of a result. |
| Details | `GlobalSearchResultDetailsFunc` | Show values below the title. |
| Link | `GlobalSearchResultURLFunc` | Open another page. |
| More links | `GlobalSearchResultActionsFunc` | Offer links beside the result. |
| One link | `GlobalSearchAction` | Set a link's text, address and tab. |
| Hidden link | Leave it out of the slice | Show a link for some records or users. |
| Limit | `GlobalSearchResultsLimit` | Change the number of results. |
| Closest first | `RankGlobalSearchResults` | Put exact matches first. |
| Order | `GlobalSearchSort` | Order the groups. |
| Own source | `GlobalSearchProviders` | Add results from outside the resources. |
| Delay | `GlobalSearchDebounce` | Change the wait after typing. |
| Shortcuts | `GlobalSearchKeyBindings` | Choose the keys that open the palette. |
| Off | `WithoutGlobalSearch` | Stop the palette from searching records. |
