# Checkbox List

Let your team check several options from a list that is always in view.

## Introduction

A checkbox list shows every option at once and lets your team check several. You may pass the options to the `Options` method:

```go title="admin/customers.go" preview="A Newsletters list with What’s new this week and Sales and coupons, both checked."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers signs a customer up for the newsletters.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewCheckboxList(&c.Newsletters).Options(
					form.Option(string(models.NewsletterNewArrivals), "What's new this week"),
					form.Option(string(models.NewsletterOffers), "Sales and coupons"),
				),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

The values of the checked boxes are saved as a list. The column must be able to hold one, such as `db.JSON[[]string]`. When the form is submitted, the server checks that each value is one of the options.

If you have many options, a [select](select.md#selecting-multiple-options) takes less space. If your team should choose only one, use a [radio](radio.md).

Like every field, a checkbox list also has methods such as `Label` and `Required`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your options are an enum, you don't need to write the labels again. Pass the constants to the `EnumOptions` method, which reads the label of each one:

```go title="admin/customers.go" preview="A Newsletters list with New arrivals and Offers checked, and Back in stock not."

// EnumNewslettersForm offers every newsletter, by its label.
func EnumNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).EnumOptions(models.Newsletters...),
	)
}

```

The options appear in the order you pass the constants. The [enums page](../resources/enums.md) shows how to write the labels.

### Grouping options

You may put related options under a heading using the `OptionGroups` method:

```go title="admin/customers.go" preview="New arrivals and Back in stock under a Products heading, then Offers under a Savings heading."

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

```

`form.NewOptionGroup` takes the heading, then the options. If the options are an enum, call `EnumOptions` on the group with the constants instead.

You may also add options without a heading using `Options`. They come before the groups. A value may only appear once, even in different groups.

## Setting the default options

You may check some options in advance on the create page using the `Default` method:

```go title="admin/customers.go" preview="A Newsletters list with New arrivals and Back in stock checked, and Offers not."

// SignedUpForm signs a new customer up for the new arrivals and the
// products back in stock.
func SignedUpForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Default(string(models.NewsletterNewArrivals), string(models.NewsletterBackInStock)),
	)
}

```

If the default depends on who is creating the record, pass a function to `DefaultFunc`. In this example, "New arrivals" is checked when staff add a customer, and nothing is checked when an admin adds one:

```go title="admin/customers.go"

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

```

A default never changes a record that already exists.

## Selecting all options at once

If your team often checks every option, you may add a "Select all" link using the `BulkToggleable` method:

```go title="admin/customers.go" preview="A Newsletters list with a Select all link above its three options."

// AllNewslettersForm checks or clears every newsletter at once.
func AllNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			BulkToggleable(),
	)
}

```

If the options are in [groups](#grouping-options), each heading has a link of its own, which only changes the options under it.

Once every option is checked, a link reads "Deselect all". It never changes a disabled option. While someone searches the list, it only changes the options they see.

The links don't appear when the list has a [maximum](#limiting-the-number-of-options).

## Limiting the number of options

You may set how many options your team may check using the `MaxItems` method. Once they reach the limit, the other boxes are disabled:

```go title="admin/customers.go" preview="A Newsletters list with two options checked and the third faded, since two is the limit."

// TwoNewslettersForm signs a customer up for two newsletters at most.
func TwoNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).EnumOptions(models.Newsletters...).MaxItems(2),
	)
}

```

To set the lowest number, use the `MinItems` method:

```go title="admin/customers.go"

// PairOfNewslettersForm signs a customer up for two newsletters at least.
func PairOfNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			MinItems(2),
	)
}

```

If nothing is checked, the form sends an empty list, and the server refuses it when there is a minimum. The minimum is only skipped when a request leaves the field out or sends `null`.

### Limiting the size of a request

By default, the server refuses a request with more than 500 values for the field. You may change this number using the `MaxItemsForProcessing` method:

```go title="admin/customers.go"

// LongNewslettersForm reads up to a thousand values of a request.
func LongNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			MaxItemsForProcessing(1000),
	)
}

```

## Disabling options

Sometimes you want to show an option without letting anyone check it. You may do this using the `DisabledOptionsFunc` method:

```go title="admin/customers.go" preview="A Newsletters list with the Back in stock box faded, since it is disabled."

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

```

The server refuses a disabled option too.

Your function runs for each request. You may read the user from its context, so you may disable an option for some people only.

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `Descriptions` method:

```go title="admin/customers.go" preview="A Newsletters list with a line of text under each newsletter."

// DescribedNewslettersForm says under each newsletter what it sends.
func DescribedNewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Descriptions(models.NewsletterDescriptions()),
	)
}

```

## Drawing the options as cards

You may give each option a card of its own using the `Cards` method. The `Icons` method adds an icon to each card:

```go title="admin/customers.go" preview="Three newsletters as cards, each with an icon and a description. New arrivals and Offers are checked."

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

```

A click anywhere on a card checks its option or clears it.

Each key is an option's value. If your [enum has icons](../resources/enums.md#choosing-the-icons), pass its constants to `EnumIcons` instead. An icon needs `Cards`, so the panel refuses to start if you leave it out.

## Arranging the options in columns

By default, the options are stacked. You may split them into columns using the `Columns` method:

```go title="admin/customers.go" preview="New arrivals and Offers side by side, with Back in stock on the next row."

// TwoColumnsForm lays the newsletters out in two columns.
func TwoColumnsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Columns(2),
	)
}

```

If the form is too narrow, the list shows fewer columns.

### Changing the columns with the width

To choose the number of columns for each width yourself, use the `ResponsiveColumns` method. This list has one column, and three once the space around it is at least `MD` wide:

```go title="admin/customers.go" preview="The three newsletters side by side in one row."

// NewsletterColumnsForm lays the newsletters out in three columns from a
// medium container up.
func NewsletterColumnsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 3)),
	)
}

```

The layout page lists [how wide each size is](layout.md#container-sizes).

### Filling the columns from top to bottom

By default, the options fill each row before the next. You may fill the first column before the second using the `GridDirection` method:

```go title="admin/customers.go" preview="New arrivals above Offers in the first column, with Back in stock in the second."

// DownColumnsForm fills the first column before the second.
func DownColumnsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).
			EnumOptions(models.Newsletters...).
			Columns(2).
			GridDirection(schema.GridDirectionColumn),
	)
}

```

## Choosing related records

If your options are records in a many-to-many relationship, you may show a checkbox for each one. Pass the relationship and a function that returns the field to show as the label to `form.NewBelongsToManyCheckboxList`. This example also has a search box, which you add using the `Searchable` method:

```go title="admin/products.go" preview="Six tags in columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked."

// TagsForm checks a product's tags among the first fifty, which a search
// box narrows.
func TagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManyCheckboxList(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Columns(3).Searchable(),
	)
}

```

When the form is saved, Halogen adds and removes rows in the join table to match the checked boxes. The related model needs a resource in the same panel, and the list offers the records of that resource.

The search looks at the labels, the descriptions and the headings, in the browser. It ignores case and accents, and each word may match a different one: "create posts" finds "Create" under the heading "Posts". You may add it to any checkbox list.

:::warning
The list shows the first 50 records, in the order of their labels. You may change this number using the `OptionsLimit` method. For a long list, use a [relationship select](relationship-select.md#many-to-many-relationships), which searches all of them.
:::

You can't add your own options to a list of related records, or disable some of them.

## Loading and saving the options yourself

Sometimes neither a column nor a relationship holds the checked values. For example, another package may keep them in a table of its own. You may then write a [related value](../customization/custom-components.md), which loads the options and saves the choice.

Your type must implement `form.RelatedValue`, with its `Load` and `Save` methods, and `form.RelatedOptioner`, with its `Options` method. Then pass it to `form.NewRelatedCheckboxList` with a pointer to a field tagged `db:"-"`:

```go title="admin/products.go"

// TagSlugs keeps a product's tags by slug in its product_tag rows. Only an
// admin adds the On sale tag.
type TagSlugs struct{}

type tagRow struct {
	ID   int64  `db:"id"`
	Name string `db:"name"`
	Slug string `db:"slug"`
}

// Load returns the slugs of the tags of each of products.
func (TagSlugs) Load(ctx context.Context, products []*models.Product) ([][]string, error) {
	slugs := make([][]string, len(products))
	for i, product := range products {
		tags, err := db.Table("product_tag").WhereEq("product_id", product.ID).Pluck[int64](ctx, "tag_id")
		if err != nil {
			return nil, err
		}
		if slugs[i], err = db.Table("tags").WhereIn("id", tags).Pluck[string](ctx, "slug"); err != nil {
			return nil, err
		}
	}

	return slugs, nil
}

// Options offers every tag, and keeps On sale from a staff member.
func (TagSlugs) Options(ctx context.Context, _ *models.Product) (schema.CheckboxListOptions, error) {
	tags, err := db.Table("tags").OrderBy("name").Get[tagRow](ctx)
	if err != nil {
		return schema.CheckboxListOptions{}, err
	}
	user := auth.User[models.User](ctx)
	admin := user != nil && user.Role == models.RoleAdmin
	var options schema.CheckboxListOptions
	for _, tag := range tags {
		option := schema.SelectOption{Value: tag.Slug, Label: tag.Name}
		if tag.Slug == "sale" && !admin {
			option.Description = new("Only an admin adds this tag.")
			options.DisabledOptions = append(options.DisabledOptions, tag.Slug)
		}
		options.Options = append(options.Options, option)
	}

	return options, nil
}

// Save links product to the tags of slugs, and keeps the rows of those that it had.
func (TagSlugs) Save(ctx context.Context, product *models.Product, slugs []string, _ *form.Save) (*form.Change, error) {
	tags, err := db.Table("tags").WhereIn("slug", slugs).Pluck[int64](ctx, "id")
	if err != nil {
		return nil, err
	}
	_, err = model.Sync(ctx, product, "tags", tags)

	return nil, err
}

// TagSlugsForm checks a product's tags in three columns.
func TagSlugsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewRelatedCheckboxList[models.Product](&p.TagSlugs, TagSlugs{}).Columns(3).Searchable(),
	)
}

```

The `Load` method returns the saved values of each record, and `Save` receives the values that your team checked. Halogen saves them in the same transaction as the record, so a failure undoes both.

The options may differ for each record and user. In this example, only an admin can add the "On sale" tag.

`Options` returns a `schema.CheckboxListOptions`. Its `Options` field holds the options, and its `OptionGroups` field holds those under a heading. You may add a line of text to an option with its `Description` field. To stop anyone from checking an option, add its value to `DisabledOptions`.

Nobody can add a value that is disabled or that you don't offer, but a record that already holds it may keep it. The server checks this first, then calls the `Check` method of your type, if you wrote one.

These lists take their options from your type alone, so methods such as `Options`, `OptionGroups`, `Descriptions`, `Icons` and `DisabledOptionsFunc` don't apply to them.

## Available methods

A checkbox list also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `Options`, `EnumOptions`, `OptionGroups` | Supply value and label pairs, enum choices or named groups. |
| Starting options | `Default`, `DefaultFunc` | Check options in advance on the create page. |
| Bulk selection | `BulkToggleable` | Add a link that checks or clears every option. |
| Count | `MinItems`, `MaxItems` | Bound the number of checked options. |
| Related records | `OptionsLimit` | Change how many related records the list shows. |
| Request limit | `MaxItemsForProcessing` | Change the 500-value processing limit. |
| Unavailable choices | `DisabledOptionsFunc` | Show options that nobody can check or save. |
| Details | `Descriptions` | Explain each option under its label. |
| Cards | `Cards` | Draw each option as a card. |
| Icons | `Icons`, `EnumIcons` | Show an icon on each card. |
| Columns | `Columns`, `ResponsiveColumns` | Split the options into columns. |
| Fill direction | `GridDirection` | Fill the columns across or down. |
| Search | `Searchable` | Filter the options by their label, description and heading. |
| Related records | `NewBelongsToManyCheckboxList` | Save the choice through a join table. |
| Custom storage | `NewRelatedCheckboxList` | Load the options and save the choice in your own code. |
