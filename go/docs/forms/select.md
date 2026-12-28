# Select

Let your team choose one or more options from a list.

## Introduction

A select lets your team choose from a list of options. You may pass the options to the `Options` method:

```go title="admin/orders.go" preview="An open Status select offering Waiting for payment, Being packed and With the carrier, which is chosen."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders names each open status by what happens to the order next.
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
			return form.New(
				form.NewSelect(&o.Status).Options(
					form.Option(string(models.OrderStatusPending), "Waiting for payment"),
					form.Option(string(models.OrderStatusProcessing), "Being packed"),
					form.Option(string(models.OrderStatusShipped), "With the carrier"),
				),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

```

Each option has a value and a label. Your team sees the label, and only the value is saved, so you may change a label later without updating your records.

You don't need to write a validation rule for the options. When the form is submitted, the server checks that the value is one of them.

Like every field, a select also has methods such as `Label`, `Required` and `HelperText`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your column is an enum, you don't need to list its cases again. The `EnumOptions` method reads their labels for you:

```go title="admin/order_forms.go" preview="An open Status select offering the five order statuses, with Shipped chosen."

// StatusForm offers every status, by its label.
func StatusForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...))
}

```

The options appear in the order you pass the constants. The [enums page](../resources/enums.md) shows how to write the labels.

### Grouping options

If the list is long, you may put related options under a heading using the `OptionGroups` method:

```go title="admin/customer_forms.go" preview="An open Country select with Canada and United States under North America, and France and Germany under Europe."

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

```

A value may only appear once, even in different groups.

### Boolean options

For a boolean column, the `Boolean` method offers "Yes" and "No":

```go title="admin/products.go" preview="An open Featured select offering Yes, which is chosen, and No."

// FeaturedForm chooses Yes or No for whether the home page features the
// product.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(form.NewSelect(&p.Featured).Boolean())
}

```

### Countries, currencies, languages and time zones

Halogen includes these lists, so you don't have to write them yourself. A country select saves a two-letter code, such as `VN`, and shows the country's name in the user's language:

```go title="admin/customer_forms.go" preview="An open Country select with a search field, listing every country from Afghanistan on."

// CountryCodeForm writes the country's two-letter code.
func CountryCodeForm(c *models.Customer) *form.Form {
	return form.New(form.NewCountrySelect(&c.Country).Required())
}

```

A time zone is saved by its name, such as `Asia/Ho_Chi_Minh`:

```go title="admin/team_forms.go"

// TimeZoneForm chooses the time zone that a team member works in.
func TimeZoneForm(u *models.User) *form.Form {
	return form.New(form.NewTimeZoneSelect(&u.Timezone))
}

```

For a currency, use `form.NewCurrencySelect`, which saves a code such as `VND`. For a language, use `form.NewLanguageSelect`, which saves a tag such as `vi`.

All four lists have a search box. To move the options your team uses most to the top, use the `Preferred` method:

```go title="admin/customer_forms.go" preview="An open Country select with United States and United Kingdom above the other countries."

// LeadingCountriesForm offers every country, with the two that most customers
// live in first.
func LeadingCountriesForm(c *models.Customer) *form.Form {
	return form.New(form.NewCountrySelect(&c.Country).Preferred("US", "GB"))
}

```

To offer only some of them, use the `Only` method. In this example, your team chooses between two languages:

```go title="admin/team_forms.go" preview="An open Locale select offering English, which is chosen, and Spanish."

// LanguageForm chooses one of the panel's two languages.
func LanguageForm(u *models.User) *form.Form {
	return form.New(form.NewLanguageSelect(&u.Locale).Only("en", "es"))
}

```

## Searching options

When there are many options, you may add a search box using the `Searchable` method:

```go title="admin/customer_forms.go" preview="An open Country select whose field takes text to search, offering Canada and United States."

// SearchableCountryForm lets the team type to narrow the countries.
func SearchableCountryForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).
			Options(form.Option("Canada", "Canada"), form.Option("United States", "United States")).
			Searchable(),
	)
}

```

The search runs in the browser, over the options that are already on the page.

### Searching on the server

If you have too many options to load at once, you may search for them on the server instead. Pass a function to `SearchResultsFunc`. It receives what the user typed and returns the options that match, so it may query your database or call another service.

You also need the `OptionLabelsFunc` method, which returns the label of a value that is already saved. When someone opens a record to edit it, they haven't searched for anything yet, and the saved value has no label:

```go title="admin/shipping_countries.go"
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

```

:::warning
Halogen also uses this label to validate the form. If you return a label for a value, users may save that value. Only return labels for values they are allowed to choose.
:::

If your options are records of another model, use a [relationship select](relationship-select.md) instead. It searches them for you.

### Changing the search delay

Halogen waits for the user to stop typing before it searches on the server. If your search is slow or expensive, you may wait longer using the `SearchDebounce` method:

```go title="admin/order_forms.go"

// CustomerLookupForm waits half a second after the last key before it
// searches the customers.
func CustomerLookupForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			SearchDebounce(500 * time.Millisecond),
	)
}

```

## Options that depend on another field

Sometimes the options depend on another field, as the regions of a country do. You may load them using the `OptionsFunc` method:

```go title="admin/customers.go" preview="A customer in the United States, with an open Region select offering California, New York and Texas."
import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// regionsOf returns the regions of the customer's country.
func regionsOf(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	switch parents[0] {
	case "Canada":
		return []schema.SelectOption{
			{Value: "ON", Label: "Ontario"},
			{Value: "QC", Label: "Quebec"},
		}, nil
	case "United States":
		return []schema.SelectOption{
			{Value: "CA", Label: "California"},
			{Value: "NY", Label: "New York"},
			{Value: "TX", Label: "Texas"},
		}, nil
	default:
		return nil, nil
	}
}

// AddressForm offers the regions of the chosen country.
func AddressForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewSelect(&c.Region).OptionsFunc(regionsOf, &c.Country),
	)
}

```

Until the user chooses a country, there are no regions to choose. When they change the country, Halogen loads the regions again and clears the chosen one if it isn't among them. When the form is saved, the server checks that the region belongs to the country.

To depend on several fields, pass them all after the function. It receives their values as strings, in the same order:

```go title="admin/orders.go"

// shippingMethods returns the methods for the order's country and gift wrap.
func shippingMethods(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	country, giftWrap := parents[0], parents[1] == "true"
	methods := []schema.SelectOption{{Value: "standard", Label: "Standard"}}
	if !giftWrap {
		methods = append(methods, schema.SelectOption{Value: "express", Label: "Express"})
	}
	if country == "United States" {
		methods = append(methods, schema.SelectOption{Value: "pickup", Label: "Pickup"})
	}

	return methods, nil
}

// ShippingMethodForm offers the methods that the order may ship by.
func ShippingMethodForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.ShippingMethod).
			OptionsFunc(shippingMethods, &o.ShippingCountry, &o.GiftWrap),
	)
}

```

### Depending on the form around an item

A select in an item of a [repeater](repeater.md) or a [builder](builder.md) may depend on a field of the form around it. Pass the pointer from the function of that form. Here each address offers the cities of the customer's country:

```go title="admin/customers.go"

// citiesOf returns the cities that the shop ships to in the customer's country.
func citiesOf(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	switch parents[0] {
	case "Canada":
		return []schema.SelectOption{
			{Value: "Montreal", Label: "Montreal"},
			{Value: "Toronto", Label: "Toronto"},
		}, nil
	case "United States":
		return []schema.SelectOption{
			{Value: "Austin", Label: "Austin"},
			{Value: "New York", Label: "New York"},
		}, nil
	default:
		return nil, nil
	}
}

// CityForm offers each address the cities of the customer's country.
func CityForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewSelect(&a.City).OptionsFunc(citiesOf, &c.Country),
			}
		}),
	)
}

```

When the user changes the country, every address loads its cities again and clears a city that isn't among them. When the form is saved, the server checks each city against the country that is saved with it.

You may pass pointers of the item and of the form around it together.

## Selecting multiple options

If your column stores a list, your team may choose several options. Use the `Multiple` method:

```go title="admin/customer_forms.go" preview="An open Newsletters select with New arrivals and Offers chosen, and Back in stock not."

// NewslettersForm chooses the newsletters the customer asked for.
func NewslettersForm(c *models.Customer) *form.Form {
	return form.New(form.NewSelect(&c.Newsletters).EnumOptions(models.Newsletters...).Multiple())
}

```

The column must be able to hold a list, such as `db.JSON[[]string]`.

### Limiting the number of options

You may set how many options your team must choose using `MinItems`, and how many they may choose using `MaxItems`:

```go title="admin/customer_forms.go"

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

```

### Reordering the selected options

If the order matters, use the `Reorderable` method. Your team may then drag the chosen options or move them with the arrows, and the list is saved in that order:

```go title="admin/customer_forms.go" preview="A Newsletters select holding the first two choices, each with a drag handle, two arrows and a remove button."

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

```

### Limiting the size of a request

By default, the server refuses a request with more than 500 chosen options. You may change this number using the `MaxItemsForProcessing` method:

```go title="admin/customers.go"

// CappedNewslettersForm refuses a request that sends more than 20.
func CappedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Multiple().
			MaxItemsForProcessing(20),
	)
}

```

## Setting a default option

You may choose an option in advance on the create page using the `Default` method:

```go title="admin/customer_forms.go"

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

```

If the default depends on who is creating the record, pass a function to `DefaultFunc`. In this example, orders that an admin creates start as already paid:

```go title="admin/order_forms.go"

// StatusForUserForm starts an admin's order at Processing, since admins
// enter the orders that a customer pays by invoice, already paid, and the
// staff's at Pending.
func StatusForUserForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).
			EnumOptions(models.OrderStatuses...).
			DefaultFunc(func(ctx context.Context) (models.OrderStatus, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return models.OrderStatusProcessing, nil
				}
				return models.OrderStatusPending, nil
			}),
	)
}

```

A default never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `DisabledOptionsFunc` method. In this example, only the carrier marks an order as delivered:

```go title="admin/order_forms.go" preview="An open Status select with Delivered faded, since it is disabled."

// CarrierDeliversForm leaves Delivered to the carrier's tracking, which
// marks an order delivered, never the team.
func CarrierDeliversForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).
			EnumOptions(models.OrderStatuses...).
			DisabledOptionsFunc(func(_ context.Context, value string) bool {
				return value == string(models.OrderStatusDelivered)
			}),
	)
}

```

The server refuses a disabled option too.

Your function runs for each request. You may read the user from its context, so you may disable an option for some people only.

If you already know which values to disable, pass them to the `DisabledOptions` method instead of writing a function.

### Preventing the same option twice in a repeater

Inside a [repeater](repeater.md), you may want each item to have a different option. The `DistinctSiblingOptions` method disables the options that other items have already taken:

```go title="admin/customers.go" preview="Two addresses, the first labelled Home. The open select of the second has Home faded, and offers Work and Warehouse."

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

```

If two items are submitted with the same option anyway, the later one shows an error.

## Customizing the options

### Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `Descriptions` method:

```go title="admin/customer_forms.go" preview="An open Newsletters select with a line of text under each newsletter."

// DescribedNewslettersForm says under each newsletter what it sends.
func DescribedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Multiple().
			Descriptions(models.NewsletterDescriptions()),
	)
}

```

### Adding icons

You may show an icon beside each option. If your [enum has icons](../resources/enums.md#choosing-the-icons), pass its constants to `EnumIcons`:

```go title="admin/order_forms.go" preview="An open Status select with an icon before each status."

// StatusIconsForm shows each status's icon before its label.
func StatusIconsForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).EnumIcons(models.OrderStatuses...))
}

```

### Opening the list above the field

By default, the list opens below the field, or above it when there isn't enough room. To always open it above, use the `Position` method:

```go title="admin/customer_forms.go"

// CountryAboveForm opens the countries above the select.
func CountryAboveForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).
			Options(form.Option("Canada", "Canada"), form.Option("United States", "United States")).
			Position(schema.SelectPositionTop),
	)
}

```

## Customizing the empty state

### Preventing the selection from being cleared

If your column is nullable and the field isn't required, your team may clear their choice. You may stop this using the `WithoutSelectablePlaceholder` method. They may still leave the field empty, but once they have chosen an option, they can only change it to another one:

```go title="admin/customers.go" preview="An open Region select reading Choose a state, offering California, New York and Texas."

// StateForm keeps the state once the team has chosen one.
func StateForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Region).
			Options(form.Option("CA", "California"), form.Option("NY", "New York"), form.Option("TX", "Texas")).
			Placeholder("Choose a state").
			WithoutSelectablePlaceholder(),
	)
}

```

This only changes what the form offers. If the server must refuse an empty value, use `Required`.

### Changing the empty message

When a list has no options, or a search finds none, it says "No options found". You may change this text using the `EmptyMessage` method:

```go title="admin/customers.go" preview="An open Region select saying Addresses in this country have no region."

// RegionMessagesForm says why some countries offer no region.
func RegionMessagesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Region).
			OptionsFunc(regions, &c.Country).
			EmptyMessage("Addresses in this country have no region."),
	)
}

```

A good message says what to do next. This one sends your team to the page where they can add the missing customer:

```go title="admin/order_forms.go"

// CustomerNotFoundForm sends the team to Customers when a search finds no
// one.
func CustomerNotFoundForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			EmptyMessage("No customer by that name. Add them from Customers first."),
	)
}

```

To change the text of every select in the panel, [change the panel's own text](../panels/languages.md#reword-english-messages) instead.

## Adding text or an icon beside the field

You may show text before the field using `Prefix` and after it using `Suffix`. The text isn't saved with the value:

```go title="admin/customer_forms.go" preview="A Discount select on 10 with a % off add-on after it."

// DiscountSuffixForm shows the discount's unit after its choices.
func DiscountSuffixForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Discount).
			Options(form.Option("0", "0"), form.Option("5", "5"), form.Option("10", "10"), form.Option("15", "15")).
			Suffix("% off"),
	)
}

```

To show an icon instead, use `PrefixIcon` or `SuffixIcon`:

```go title="admin/order_forms.go" preview="A Status select showing Shipped with a truck icon before the control."

// TruckBeforeStatusForm draws a truck before the status.
func TruckBeforeStatusForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).PrefixIcon(schema.IconTruck))
}

```

## Available methods

A select also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `Options`, `EnumOptions`, `OptionGroups` | Supply value and label pairs, enum choices or named groups. |
| Yes and no | `Boolean` | Offer both states of a boolean. |
| Dependent choices | `OptionsFunc` | Reload from [other fields](conditional-fields.md#dependent-options). |
| Server search | `SearchResultsFunc`, `OptionLabelsFunc` | Find matches and resolve stored values. |
| Standard codes | `NewTimeZoneSelect`, `NewCountrySelect`, `NewCurrencySelect`, `NewLanguageSelect` | Offer time zones, countries, currencies or languages. |
| Code lists | `Only`, `Preferred` | Restrict accepted codes or put favourites first. |
| List column | `Multiple`, `MinItems`, `MaxItems` | Declare multiple selection explicitly and bound the count. |
| Order | `Reorderable` | Save the order the user chooses. |
| Request limit | `MaxItemsForProcessing` | Change the 500-value processing limit. |
| Repeater | `DistinctSiblingOptions` | Disable choices taken by siblings and reject duplicates. |
| Search | `Searchable`, `SearchDebounce` | Filter labels or set the delay before a search. |
| Details | `Descriptions`, `Icons`, `EnumIcons` | Explain or illustrate choices. |
| Unavailable choices | `DisabledOptionsFunc`, `DisabledOptions` | Show options the user can't select or save. |
| Empty message | `EmptyMessage` | Set the text shown when there is nothing to choose. |
| Clearing | `WithoutSelectablePlaceholder` | Remove the empty choice and clear button. |
| Menu | `Position` | Choose the opening side. |
| Affixes | `Prefix`, `Suffix`, `PrefixIcon`, `SuffixIcon` | Put text or icons beside the control. |
