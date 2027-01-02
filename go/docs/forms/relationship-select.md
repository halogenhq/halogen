# Relationship Select

Let your team choose related records, create one without leaving the form or pick one from a tree.

## Introduction

A relationship select lets your team choose a record of another model, such as the customer of an order. Create a select on the foreign key, then pass the relationship and the column to show as the label to the `Relationship` method:

```go title="admin/orders.go" preview="An open Customer select offering Ethan Carter, who is chosen, Hugo Fontaine and Poppy Turner."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders chooses the customer of an order.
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
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
					Label("Customer").
					Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

Your team sees the customers' names, and the key of the chosen one is saved in `customer_id`.

The options load when someone opens the list. As they type, Halogen searches the records on the server. The list loads 50 records at a time, and more as someone scrolls to its end.

By default, a search reads every related record. If there are many and your database is PostgreSQL, let the table of the related resource search the same column by [trigrams](../tables/searching.md#trigram), and create the trigram index of that column. The select then reads the same index.

For options that aren't records, use a plain [select](select.md). Both have the same methods for the [placeholder and messages](select.md#customizing-the-empty-state), the [search delay](select.md#changing-the-search-delay) and the [icons and text beside the field](select.md#adding-text-or-an-icon-beside-the-field).

### Which records appear

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start.

The select offers the records that this resource lets the user list. It follows the resource's query and its `ViewAny` [policy](../users/policies.md). When the form is saved, the server checks that the chosen record is one of them. A record that was already chosen may stay, even if the user can't list it.

## Setting a default record

You may choose a record in advance on the create page by passing its key to the `Default` method:

```go title="admin/products.go" preview="A Category select on a create page, with Audio chosen in advance."

// AudioFirstForm starts a product in Audio, category 1, which most of the
// shop's products belong to.
func AudioFirstForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).
			Label("Category").
			Required().
			Default(1),
	)
}

```

If the default depends on who is creating the record, pass a function that returns the key to `DefaultFunc`, as you would for any [select](select.md#setting-a-default-option).

## Many-to-many relationships

To choose several records through a join table, use `form.NewBelongsToManySelect` with a function that returns the field to show. In this example, a product has many tags:

```go title="admin/products.go" preview="A Tags select holding Wireless, Noise cancelling, Bestseller and Travel, open on the list of six tags."

// LinkedTagsForm chooses the tags that the product carries.
func LinkedTagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }),
	)
}

```

When the form is saved, Halogen adds and removes rows in the join table to match the choice. It does this in the same transaction as the record, so a failure undoes both.

For a short list of records, you may show them all as a [checkbox list](checkbox-list.md#choosing-related-records) instead. To let your team fill in columns of each join row, use a [repeater](repeater.md#editing-a-join-table).

### Limiting the number of records

You may set how many records your team must choose using `MinItems`, and how many they may choose using `MaxItems`:

```go title="admin/products.go"

// LimitedTagsForm takes one to ten tags.
func LimitedTagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).MinItems(1).MaxItems(10),
	)
}

```

If nothing is chosen, the form sends an empty list, and the server refuses it when there is a minimum. The minimum is only skipped when a request leaves the field out or sends `null`.

By default, a request may hold 500 keys. You may [change this limit](select.md#limiting-the-size-of-a-request) as you would for any select.

### Saving values to the join table

Your join table may have columns of its own. If the form should always write the same values to them, use the `PivotData` method. Here, every tag that the form saves is marked as curated:

```go title="admin/products.go"
form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Preload().PivotData(models.ProductTag{Curated: true}),
```

Halogen writes these values to the rows it adds and to the rows it keeps.

## Limiting the records

You may offer only some of the records using the `Scope` method. Your function receives the query. If the choice depends on the user, use `QueryFunc`, whose function receives the context, the query and the user. If you use both, both apply. In this example, staff who take phone orders can only choose customers in Canada:

```go title="admin/orders.go"

// PhoneOrderForm offers Canadian customers alone, since the phone line
// serves Canada.
func PhoneOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			Scope(func(query *model.Builder[models.Customer]) *model.Builder[models.Customer] {
				return query.WhereEq("country", "Canada")
			}),
	)
}

```

The same query applies when the form is saved, so the server refuses any other record.

By default, the records are in the order of the label's column. If your query orders them, the list follows that order.

### Leaving out the record being edited

Some models relate to themselves, such as a category with a parent category. A record shouldn't be its own parent, so you may leave it out using the `IgnoreRecord` method:

```go title="admin/categories.go"

// ParentForm chooses a category's parent, never itself or one under it.
func ParentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).
			Label("Parent").
			IgnoreRecord(),
	)
}

```

This example shows the categories as a [tree](#tree-selects). In a tree, the method also leaves out every record below the one being edited.

## Searching other columns

By default, the search looks in the column that you show as the label. You may search other columns using the `SearchableColumns` method:

```go title="admin/orders.go"

// CustomerByEmailForm finds a customer by name or email.
func CustomerByEmailForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			SearchableColumns(func(c *models.Customer) []any { return []any{&c.Name, &c.Email} }),
	)
}

```

These columns replace the label's, so add that one to the list if your team should still search by it.

## Customizing the options

### Changing the label

If one column can't tell two records apart, you may build the label yourself using the `OptionLabelFunc` method:

```go title="admin/orders.go" preview="An open Customer select with each customer’s email in brackets after the name."

// LabelledCustomerForm tells two customers of one name apart.
func LabelledCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			OptionLabelFunc(func(_ context.Context, c *models.Customer) string {
				return fmt.Sprintf("%s (%s)", c.Name, c.Email)
			}),
	)
}

```

This only changes the label. The search and the order still use the column that you chose.

### Adding descriptions

You may show a line of text under each label using the `OptionDescriptionFunc` method:

```go title="admin/orders.go" preview="An open Customer select with each customer’s email under the name."

// DescribedCustomerForm shows each customer's email under their name.
func DescribedCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			OptionDescriptionFunc(func(_ context.Context, c *models.Customer) string { return c.Email }),
	)
}

```

Return an empty string for a record that has nothing to show.

### Adding images

You may show an image before each label using the `OptionImageFunc` method. Your function returns the URL of the image:

```go title="admin/products.go" preview="An open Category select with a small round picture before each category."

// PicturedCategoryForm shows each category's image before its name.
func PicturedCategoryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).
			Label("Category").
			Required().
			OptionImageFunc(func(c *models.Category) string {
				if c.Image == nil {
					return ""
				}
				return "/storage/" + *c.Image
			}),
	)
}

```

Return an empty string for a record without an image.

## Loading the options

By default, the options load when someone opens the list. You may load them with the page instead using the `Preload` method:

```go title="admin/orders.go"

// PreloadedCustomerForm loads the first customers with the page.
func PreloadedCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			Preload(),
	)
}

```

The list then opens without a wait, but the page makes one more request each time someone opens it.

The list holds 50 records at a time. You may change this number using the `OptionsLimit` method:

```go title="admin/orders.go"

// ShortCustomerForm loads twenty customers at a time.
func ShortCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			OptionsLimit(20),
	)
}

```

## Creating a record from the select

Your team may need a record that doesn't exist yet. You may let them create it without leaving the form using the `CreateOptionForm` method:

```go title="admin/products.go"

// TagsForm creates a tag that the shop lacks without leaving the product.
func TagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).CreateOptionForm(),
	)
}

```

When someone types a name in the list, the last option offers to create a record with it. A window opens with the form of the related resource, and the name is filled in already. Once the record is saved, the select chooses it.

The record is created as it would be on the related resource's own page, with the same policy, validation and [hooks](../resources/lifecycle-hooks.md). The option only appears for users who may list the related records and create one.

### Using a shorter form

The full form may be more than your team needs at that moment. You may ask for fewer fields using the `CreateOptionFormWith` method:

```go title="admin/orders.go"

// NewCallerForm creates a customer from a call, who gives a name, an email
// and a country, and the phone later.
func NewCallerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			CreateOptionFormWith(func(c *models.Customer) *form.Form {
				return form.New(
					form.NewTextInput(&c.Name).Required().MaxLength(255),
					form.NewTextInput(&c.Email).Email().Required().Unique(),
					form.NewTextInput(&c.Country).Required().MaxLength(100),
				)
			}),
	)
}

```

Each field must also be in the related resource's own form, or the panel doesn't start.

Include every field that a new record needs. If one is missing, the panel doesn't start.

### Editing the chosen record

You may also let your team correct the chosen record using the `EditOptionForm` method. It adds a pencil button inside the field:

```go title="admin/orders.go" preview="An order’s Edit page with a pencil button inside the Customer select, where Ethan Carter is chosen."

// EditedCustomerForm creates a customer, and edits the chosen one.
func EditedCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			CreateOptionForm().
			EditOptionForm(),
	)
}

```

The button opens the form of the related resource. Saving it works as it does on that resource's own edit page, with the same validation and hooks. The label in the select then changes to match.

The button appears for users who may list the related records. To open the form and save it, they must also be allowed to update the chosen record.

A select of several records can't have this button. If it does, the panel doesn't start.

### Where a select may open a form

A select may create and edit its options in:

- the form of a resource or a [relation manager](../resources/managing-relationships.md)
- an item of a [repeater](repeater.md) or a [builder](builder.md), and the fields of a [related record](sections.md#edit-one-related-record)
- the modal of a resource's or a relation manager's [action](../actions/modals.md#collecting-input)

The select that opened the window chooses the record, so a new speaker lands in the item that asked for one. In a modal, the user must be allowed to run the action too.

The panel doesn't start if you use these methods in a filter, a page or a dashboard, or in the options of an export or an import.

## Choosing a record from a table

A name isn't always enough to find the right record. You may let your team choose from the table of the related resource using the `TableSelect` method:

```go title="admin/orders.go" preview="An order’s Edit page with a table button inside the Customer select, where Ethan Carter is chosen."

// CustomerTableForm chooses the customer from the customers' table too.
func CustomerTableForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			TableSelect(),
	)
}

```

The button opens the table in a window, with its columns, search, sorting, filters and tabs. The table only lists the records that the select offers, and it leaves out the resource's actions. The button only appears for users who may list those records.

Your team may still search in the select itself. The table works in the form of a resource or a [relation manager](../resources/managing-relationships.md). An item and a modal can't open one.

## Tree selects

If your records form a tree, such as categories within categories, you may show them that way. Pass the foreign key, the relationship, the related record's label and the key of its parent to `form.NewTreeSelect`:

```go title="admin/products.go" preview="An open Category tree with Headphones chosen under Audio, and Kitchen closed."

// CategoryForm chooses the product's category from the category tree.
func CategoryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTreeSelect(&p.CategoryID, &p.Category, &p.Category.Name, &p.Category.ParentID).
			Label("Category").
			Required(),
	)
}

```

By default, the tree opens the branches that lead to the chosen record. You may open every branch using the `Expanded` method:

```go title="admin/products.go" preview="An open Category tree with the branches of Audio and Kitchen open."

// ExpandedCategories opens every branch of the category tree.
func ExpandedCategories(p *models.Product) *form.Form {
	return form.New(
		form.NewTreeSelect(&p.CategoryID, &p.Category, &p.Category.Name, &p.Category.ParentID).
			Label("Category").
			Required().
			Expanded(),
	)
}

```

A tree loads its records at once and has no search. By default, it takes the first 1,000, in the order of their labels. You may change this number using the `OptionsLimit` method. For a long list, use a relationship select.

You may limit the records of a tree using `Scope`. If your query leaves out a record, the records below it don't appear either.

## Choosing between several models

A polymorphic relationship may point to records of more than one model. For example, a banner on the store's home page may open a product or a category:

```go title="models/banner.go"
import "go.laravel.com/model"

// BannerTarget is what a banner on the store's home page opens: a *Product
// or a *Category.
type BannerTarget interface{ bannerTarget() }

func (*Product) bannerTarget()  {}
func (*Category) bannerTarget() {}

// Banner is a picture on the store's home page.
type Banner struct {
	model.Model

	ID         int64  `json:"id"`
	Heading    string `json:"heading"`
	TargetType string `json:"target_type"`
	TargetID   int64  `json:"target_id"`

	Target BannerTarget `json:"target,omitzero" model:"morph_to"`
}

```

List both models in the `Morphs` option of your application, so Laravel can find them by name.

You may edit both columns of the relationship with one field. Your team chooses the type first, then a record of that type. Pass the relationship to `form.NewMorphToSelect` with a `form.NewMorphToSelectType` for each model:

```go title="admin/banners.go" preview="An Opens field with Product chosen as the type and Aria Wireless Headphones as the record."

// BannerForm picks what a banner opens.
func BannerForm(b *models.Banner) *form.Form {
	return form.New(
		form.NewMorphToSelect(&b.Target,
			form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }),
			form.NewMorphToSelectType(func(c *models.Category) *string { return &c.Name }),
		).Label("Opens"),
	)
}

```

Each type takes a function that returns the field to show as the label of its records. When someone changes the type, the chosen record is cleared.

Each model needs a resource in the panel, and the field follows the [same rules](#which-records-appear) as any relationship select. You may add each model once.

If either column can't be null, the field is required without calling `Required`. If both can be null, your team may leave both empty, but not only one.

The field also has the methods from the [fields page](fields.md) that set its label and placeholder, require it, disable it, hide it or place it in the grid.

### Customizing each type

By default, the label of a type comes from the model's morph name, so `blog_post` becomes "Blog post". You may change it using the `Label` method of the type. Each type also has its own query, search columns and options:

```go title="admin/banners.go" preview="A field with Catalog product chosen, open on three products with a product code under each name."
form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }).
	Label("Catalog product").
	Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
		return query.WhereEq("status", models.ProductStatusActive)
	}).
	SearchableColumns(func(p *models.Product) []any { return []any{&p.Name, &p.SKU} }).
	OptionDescriptionFunc(func(_ context.Context, product *models.Product) string { return product.SKU }),
```

A type has the same methods as a relationship select for [labels, descriptions and images](#customizing-the-options) and for the [number of records](#loading-the-options) to load.

You may also let your team create, edit or choose the records of a type in a window:

```go title="admin/banners.go"
form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }).TableSelect(),
form.NewMorphToSelectType(func(c *models.Category) *string { return &c.Name }).CreateOptionForm().EditOptionForm(),
```

### Using the field in a repeater

You may use the field in a [repeater](repeater.md) too. Its types can't open forms or tables there, so leave out those methods. Put both columns on the item:

```go title="models/carousel.go"
import (
	"go.laravel.com/db"
	"go.laravel.com/model"
)

// Slide is a slide of the home page's carousel, which opens a product or a
// category.
type Slide struct {
	Heading    string `json:"heading"`
	TargetType string `json:"target_type"`
	TargetID   int64  `json:"target_id"`

	Target BannerTarget `json:"target,omitzero" model:"morph_to"`
}

// Carousel is the home page's carousel.
type Carousel struct {
	model.Model

	ID     int64            `json:"id"`
	Slides db.JSON[[]Slide] `json:"slides"`
}

```

Then add the field to the form of the item:

```go title="admin/carousels.go"

// CarouselForm picks what each slide of the carousel opens.
func CarouselForm(c *models.Carousel) *form.Form {
	return form.New(form.NewRepeater(&c.Slides).Schema(func(s *models.Slide) []form.Component {
		return []form.Component{
			form.NewTextInput(&s.Heading).Required().MaxLength(80),
			form.NewMorphToSelect(&s.Target,
				form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }),
				form.NewMorphToSelectType(func(c *models.Category) *string { return &c.Name }),
			),
		}
	}))
}

```

## Available methods

A relationship select also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| One record | `NewSelect`, `Relationship` | Save the key of the chosen record. |
| Several records | `NewBelongsToManySelect` | Save the selection through a join table. |
| Starting record | `Default`, `DefaultFunc` | Choose a record in advance on the create page. |
| Count | `MinItems`, `MaxItems` | Bound the number of selected records. |
| Join values | `PivotData` | Write fixed values to the join rows. |
| Records | `Scope`, `QueryFunc` | Limit the records that can be found and saved. |
| Own record | `IgnoreRecord` | Leave out the record being edited. |
| Search | `SearchableColumns` | Search other columns than the label's. |
| Details | `OptionLabelFunc`, `OptionDescriptionFunc`, `OptionImageFunc` | Build a label, a description or an image from each record. |
| Loading | `Preload`, `OptionsLimit` | Load the options with the page or change how many load at a time. |
| Create | `CreateOptionForm`, `CreateOptionFormWith` | Create a record in a window, with its full form or a shorter one. |
| Edit | `EditOptionForm` | Edit the chosen record in a window. |
| Table | `TableSelect` | Choose from the related resource's table. |
| Tree | `NewTreeSelect`, `Expanded` | Show the records as a tree and open its branches. |
| Several models | `NewMorphToSelect`, `NewMorphToSelectType` | Choose a type, then one of its records. |
