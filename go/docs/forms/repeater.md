# Repeater

Let your team edit a list of items, each with the same fields, from a JSON column or related records.

## Introduction

A repeater lets your team add several items with the same fields, such as the addresses of a customer. Pass the fields of one item to the `Schema` method:

```go title="admin/customers.go" preview="An Addresses field holding one card with a label, a street, a city and a country, above a button to add another."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers writes the addresses that a customer ships to.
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
				form.NewRepeater(&c.Addresses).Schema(addressFields),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name))
		})
}

func addressFields(a *models.Address) []form.Component {
	return []form.Component{
		form.NewTextInput(&a.Label).Required(),
		form.NewTextInput(&a.Street).Required(),
		form.NewTextInput(&a.City).Required(),
		form.NewTextInput(&a.Country).Required(),
	}
}

```

The other examples of addresses on this page reuse `addressFields`.

The field holds the items as JSON. Its type is `db.JSON[[]Address]`, or a pointer to it. Each form field takes a pointer to a field of the item:

```go title="models/customer.go"

// Address is an address that a customer ships to, one of the list on their
// record.
type Address struct {
	// Label is what the customer calls it, such as "Home" or "Office".
	Label      string  `json:"label"`
	Street     string  `json:"street"`
	City       string  `json:"city"`
	PostalCode *string `json:"postal_code"`
	Country    string  `json:"country"`
	// Primary is where an order ships unless the customer picks another.
	Primary bool `json:"primary"`
}

```

:::warning
Each save writes the whole list again. If a field of the item isn't in the form, it goes back to its zero value. To keep a value without showing it, use a [hidden field](hidden.md).
:::

If each item has a different set of fields, use a [builder](builder.md). For a list of plain words, use a [tags input](tags-input.md). Like every field, a repeater has methods for its [label, help and required mark](fields.md).

## Arranging the items

### Putting fields in columns

By default, the fields of an item are stacked. You may put them side by side using the `Columns` method of the repeater:

```go title="admin/customers.go" preview="An address whose four fields sit in two columns."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	Columns(2),
```

### Showing the cards in a grid

You may put the cards themselves side by side using `Grid`:

```go title="admin/customers.go" preview="Two address cards side by side."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	Grid(2),
```

On a narrow screen, the cards are stacked again.

### Using a table

If the items have a few short fields, you may show each one as a row using the `Table` method. In this example, a buying guide has a list of links:

```go title="admin/guides.go" preview="A table of two links, each row with a label, an address and a toggle for a new tab."

// Link is a page that a guide sends its readers to.
type Link struct {
	Label  string `json:"label"`
	URL    string `json:"url"`
	NewTab bool   `json:"new_tab"`
}

// LinksForm writes the guide's links as the rows of a table.
func LinksForm(g *Guide) *form.Form {
	return form.New(
		form.NewRepeater(&g.Links).
			Schema(func(l *Link) []form.Component {
				return []form.Component{
					form.NewTextInput(&l.Label).Required(),
					form.NewTextInput(&l.URL).URL().Required(),
					form.NewToggle(&l.NewTab),
				}
			}).
			Table(
				form.NewTableColumn("Label"),
				form.NewTableColumn("Address"),
				form.NewTableColumn("New tab"),
			),
	)
}

```

Pass one `form.NewTableColumn` for each field, in the same order. If you group fields in a [layout](layout.md), the group takes one column. The panel doesn't start if the numbers differ.

If the form is narrower than 36rem, as on a phone, the fields of a row are stacked under their headings.

You may adjust each column. This table marks the first as required, hides the second heading and wraps the third:

```go title="admin/guides.go" preview="A table of links with a required Label heading, an empty heading and a centered heading over two lines."
form.NewRepeater(&g.Links).
	Schema(func(l *Link) []form.Component {
		return []form.Component{
			form.NewTextInput(&l.Label).Required(),
			form.NewTextInput(&l.URL).URL().Required(),
			form.NewToggle(&l.NewTab),
		}
	}).
	Table(
		form.NewTableColumn("Label").MarkAsRequired().Width("10rem"),
		form.NewTableColumn("Address").HiddenHeaderLabel(),
		form.NewTableColumn("Open in another tab").
			WrapHeader().
			Alignment(schema.AlignmentCenter).
			Width("6rem"),
	),
```

- `MarkAsRequired` adds an asterisk to the heading. The field itself still needs `Required`.
- `HiddenHeaderLabel` hides the heading but keeps it for screen readers.
- `WrapHeader` lets a long heading take several lines.
- `Alignment` aligns the heading.
- `Width` takes a CSS length.

### Using one field per item

If an item has a single field, you may leave out the card using `Simple`:

```go title="admin/guides.go" preview="Two tips, each a single text input with a button to delete it."

// Tip is a short piece of advice in a buying guide.
type Tip struct {
	Text string `json:"text"`
}

// TipsForm writes the guide's tips, one input each.
func TipsForm(g *Guide) *form.Form {
	return form.New(
		form.NewRepeater(&g.Tips).Simple(func(t *Tip) form.Component {
			return form.NewTextInput(&t.Text).HiddenLabel().Required()
		}),
	)
}

```

The column still holds a list of objects, and each one here has a `text`.

### Saving space

You may reduce the space around the fields using `Compact`:

```go title="admin/customers.go" preview="An address card with less space around its fields."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	Compact(),
```

This works for cards and for tables.

## Labeling the items

By default, a card's heading is its position, such as "Item 1". You may show the value of a field instead using `ItemLabel`:

```go title="admin/customers.go" preview="An address card headed Home."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }),
```

The heading changes as your team types. While the field is empty, the card shows its position.

To show both, add `ItemNumbers`:

```go title="admin/customers.go" preview="An address card headed 1. Home."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	ItemNumbers(),
```

## Adding items

### Customizing the add button

By default, the button under the list says "Add to" and the field's label. You may change its text using `AddActionLabel`:

```go title="admin/customers.go" preview="A button that says Add address under an address card."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	AddActionLabel("Add address"),
```

### Adding an item between others

By default, your team adds an item at the end. You may show a button between every two cards using the `AddBetween` method:

```go title="admin/customers.go" preview="A plus button between the Home and Office cards."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	AddBetween(),
```

This has no effect in a grid or a table.

### Copying an item

You may add a button that copies an item using `Cloneable`:

```go title="admin/customers.go" preview="An address card with a copy button beside the delete button."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	Cloneable(),
```

The copy appears right after the original.

### Starting with a few items

By default, the list is empty on the create page. You may start with a few items to fill in using `DefaultItems`. Each one holds the default values of its fields:

```go title="admin/customers.go" preview="Two empty address cards on a Create form."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	DefaultItems(2),
```

If the list has a higher [minimum](#limiting-the-number-of-items), it starts with that many instead. The edit page always shows the items that are saved.

## Limiting the number of items

You may set the lowest and highest number of items using `MinItems` and `MaxItems`:

```go title="admin/customers.go" preview="Two address cards without a button to add a third."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	MinItems(1).
	MaxItems(2),
```

Once the list is full, the buttons that add an item disappear.

The panel doesn't start if the highest number is less than the lowest, or less than the number of items the list starts with.

### Limiting the size of a request

By default, a list may hold 500 items when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. A list inside an item has a limit of its own. You may change this number using `MaxItemsForProcessing`:

```go title="admin/customers.go"
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	MaxItemsForProcessing(1_000),
```

## Requiring different values

Sometimes no two items may hold the same value. You may check this by calling the `Distinct` method on a field of the item. In this example, each address needs its own label, and only one may be the primary address:

```go title="admin/customers.go"
form.NewRepeater(&c.Addresses).
	Schema(func(a *models.Address) []form.Component {
		return []form.Component{
			form.NewTextInput(&a.Label).Required().Distinct(),
			form.NewTextInput(&a.Street).Required(),
			form.NewTextInput(&a.City).Required(),
			form.NewTextInput(&a.Country).Required(),
			form.NewToggle(&a.Primary).Distinct(),
		}
	}),
```

On a toggle, at most one item may be on. Empty fields don't count. In a field with several choices, each choice may appear in one item only.

## Reordering items

Your team may drag the items by their handles, or press the buttons that move an item up or down. The handles also work from the keyboard. Press Space to pick up an item, move it with the arrow keys and press Space again. If the items are [rows of a table](#using-a-table), the moves are in each row's menu until the form is wide enough for the buttons.

You may leave out the buttons using the `WithoutReorderingButtons` method. Only do this for a list whose order hardly matters, since some people can't drag:

```go title="admin/customers.go" preview="Two address cards, each with a handle and a delete button."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	WithoutReorderingButtons(),
```

If the order doesn't matter, you may remove the handles and the buttons using `WithoutReordering`:

```go title="admin/customers.go" preview="An address card without a handle or buttons to move it."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	WithoutReordering(),
```

## Folding the cards

If a list gets long, you may let your team fold the cards using the `Collapsible` method:

```go title="admin/customers.go" preview="An open address card with a button to fold it."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	Collapsible(),
```

To start with every card folded, use `Collapsed`. You don't need to call both methods:

```go title="admin/customers.go" preview="Two folded address cards, Home and Office."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	Collapsed(),
```

If the list has two cards or more, buttons above it fold and open all of them at once. A card opens by itself if one of its fields has an error. An item that someone adds starts open.

## Removing items

A deleted item disappears from the form at once, and from the record when someone saves the form. Until then, a message offers to put it back. You may ask your team to confirm first using `RequiresDeleteConfirmation`:

```go title="admin/customers.go" preview="A dialog that asks whether to delete Home."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	RequiresDeleteConfirmation(),
```

If your team should only edit the items that are already there, you may remove the add button using `WithoutAdding` and the delete buttons using `WithoutDeleting`:

```go title="admin/customers.go" preview="An address card without buttons to add or delete."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	WithoutAdding().
	WithoutDeleting(),
```

If the items are in a column, these methods only change the form. The server still accepts a longer or shorter list, so also limit the number of items with `MinItems` and `MaxItems`.

## Adding buttons to each item

You may add your own buttons to each item using `ExtraItemActions`. This one copies the street to the clipboard:

```go title="admin/customers.go" preview="An address card with a Copy street button in its heading."
form.NewRepeater(&c.Addresses).
	Schema(addressFields).
	ItemLabel(func(a *models.Address) *string { return &a.Label }).
	ExtraItemActions(func(a *models.Address) []form.Action {
		return []form.Action{action.NewCopyClientAction("Copy street", &a.Street)}
	}),
```

These buttons work in the browser, so they may copy a value or fill in a field. They can only use the fields of the item's form. For the actions you may use, see [form actions](form-actions.md).

## Reading the form around an item

An item may follow a field outside the list. For example, each address may ask for a postal code only when the customer lives in the United States. A [condition](conditional-fields.md#reading-the-form-around-an-item) reads such a field, and so may the [options of a select](select.md#depending-on-the-form-around-an-item).

## What an item may hold

Most fields work inside an item, with a few exceptions:

- A field can't use the `Unique` rule. To keep the items of one list different, see [requiring different values](#requiring-different-values).
- A field can't have a form action that runs on the server.
- A select can't choose from a [table](relationship-select.md#choosing-a-record-from-a-table). It may still [create and edit its options](relationship-select.md#where-a-select-may-open-a-form).
- The items of a JSON column can't hold a repeater of related records.

A JSON column is saved as a whole. If the user may not see or change one field of the items, they can't edit the list.

### Asking for a password in an item

An item may ask for a [password](text-input.md#asking-for-a-password). The page shows the item without it, and leaving the field blank keeps the saved one.

In a JSON column, Halogen gives each item a `_key`. It finds the password again after your team moves the item or changes its other fields. A copy of an item keeps the password of the original.

The key changes each time the item changes. If someone saves an older page after that, the save fails with an error on the list, and the password isn't lost.

## Editing related records

A repeater may also edit the records of a has-many relationship, such as the items of an order. Pass the relationship to `form.NewHasManyRepeater`:

```go title="admin/orders.go" preview="A table of two order items, each with a product, a quantity and a unit price."
form.NewHasManyRepeater(&o.Items).
	Schema(func(i *models.OrderItem) []form.Component {
		return []form.Component{
			form.NewSelect(&i.ProductID).
				Relationship(&i.Product, &i.Product.Name).
				Label("Product").
				Searchable().
				Required(),
			form.NewTextInput(&i.Quantity).Required().MinValue(1),
			form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
		}
	}).
	Table(
		form.NewTableColumn("Product").MarkAsRequired(),
		form.NewTableColumn("Quantity").MarkAsRequired().Width("8rem"),
		form.NewTableColumn("Unit price").MarkAsRequired().Width("10rem"),
	).
	Label("Items").
	AddActionLabel("Add item"),
```

When someone saves the form, Halogen updates these records and creates one for each item that they added or copied. This happens in the same transaction as the order, so a failure undoes everything.

:::warning
A record that is missing from the list is deleted. If its resource keeps a [trash](../resources/deleting-records.md), the record moves there, and the list leaves out the records that are already in it. If your team should only see part of the records, use a [relation manager](../resources/managing-relationships.md) instead.
:::

If you call `WithoutDeleting`, missing records stay in the database.

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start. The [policy](../users/policies.md) of that resource decides who may create, update and delete each record. If it refuses one, nothing is saved.

A relation manager also suits longer lists, since your team may search and sort them.

### Keeping the order

By default, related records are listed by their keys and can't be moved. If the related table has an integer column for the position, pass it to `OrderColumn`:

```go title="admin/guides.go"
form.NewHasManyRepeater(&g.Steps).
	Schema(func(s *GuideStep) []form.Component {
		return []form.Component{form.NewTextInput(&s.Title).Required()}
	}).
	OrderColumn(func(s *GuideStep) *int32 { return &s.Position }),
```

Your team may then reorder the items. Each save writes their positions, starting from 1.

### Repeating records inside records

The items of a has-many repeater may hold another one. In this example, a customer has orders, and each order has items:

```go title="admin/customers.go" preview="An order card with its number, total, country and date, holding a nested card for one item."
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// CustomerOrdersForm writes a customer's orders, and the lines of each.
func CustomerOrdersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&c.Orders).
			Columns(2).
			Schema(func(o *models.Order) []form.Component {
				return []form.Component{
					form.NewTextInput(&o.Number).Required().MaxLength(20),
					form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
					form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
					form.NewDateTimePicker(&o.PlacedAt).Required(),
					form.NewHasManyRepeater(&o.Items).
						Schema(orderItemFields).
						ColumnSpanFull(),
				}
			}),
	)
}

func orderItemFields(i *models.OrderItem) []form.Component {
	return []form.Component{
		form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Label("Product").Required(),
		form.NewTextInput(&i.Quantity).Required().MinValue(1),
		form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
	}
}

```

When an order is removed, its items are deleted first. If the inner repeater has `WithoutDeleting`, nobody can remove an order that still has items, and the save is refused.

### Copying the items with their record

When your team [copies a record](../actions/built-in-actions.md#copying-the-items-of-a-repeater), its items stay with the original unless you name the repeater's relationship in `CopiedItems`.

### Showing a total

A function on the repeater runs each time someone changes, adds or removes an item. Use it to [add up the items](conditional-fields.md#adding-up-a-repeater) while someone fills in the form, to [change their fields](conditional-fields.md#filling-the-items-of-a-repeater) or to [add and remove items](conditional-fields.md#adding-and-removing-the-items-of-a-repeater).

### Uploading files

An item may hold a [file upload](file-upload.md) too. This form edits the manuals of the products in a category:

```go title="admin/categories.go" preview="A Manuals field holding the name of a product and its PDF."
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ManualsForm writes the manuals of a category's products.
func ManualsForm(c *models.Category) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&c.Products).
			Schema(func(p *models.Product) []form.Component {
				return []form.Component{
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewFileUpload(&p.Manual).
						Disk("public").
						Directory("manuals").
						AcceptedFileTypes("application/pdf"),
				}
			}).
			Label("Manuals").
			WithoutAdding().
			WithoutDeleting(),
	)
}

```

### Running code when an item is saved

You may run your own code when a related record is written. The `AfterCreate` and `AfterDelete` methods run after a record is created or deleted. In this example, adding an item takes it out of the stock, and deleting it puts it back:

```go title="admin/orders.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// StockedItemsForm takes the units of each line that a save adds out of the
// stock, and puts those of a line that it removes back.
func StockedItemsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&o.Items).
			Schema(stockedItemFields).
			AfterCreate(func(ctx context.Context, item *models.OrderItem) error {
				return restock(ctx, item.ProductID, -item.Quantity)
			}).
			AfterDelete(func(ctx context.Context, item *models.OrderItem) error {
				return restock(ctx, item.ProductID, item.Quantity)
			}),
	)
}

func stockedItemFields(i *models.OrderItem) []form.Component {
	return []form.Component{
		form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Label("Product").Required(),
		form.NewTextInput(&i.Quantity).Required().MinValue(1),
		form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
	}
}

func restock(ctx context.Context, productID int64, units int32) error {
	_, err := model.Query[models.Product]().WhereEq("id", productID).Increment(ctx, "stock", int64(units))

	return err
}

```

There are two more methods:

- `AfterSave` runs after an existing record is updated, but not for an item without changes.
- `BeforeDelete` runs before a record is deleted, once the policy allows it.

Here, a changed item sends the order back to pending, and nobody can delete the items of a shipped order:

```go title="admin/orders.go"
form.NewHasManyRepeater(&o.Items).
	Schema(stockedItemFields).
	AfterSave(func(ctx context.Context, item *models.OrderItem) error {
		order, err := model.Find[models.Order](ctx, item.OrderID)
		if err != nil {
			return err
		}
		return model.Update(ctx, &order, db.Values{"status": models.OrderStatusPending})
	}).
	BeforeDelete(func(ctx context.Context, item *models.OrderItem) error {
		order, err := model.Find[models.Order](ctx, item.OrderID)
		if err != nil {
			return err
		}
		if order.ShippedAt != nil {
			return web.Errorf(http.StatusConflict, "This order has shipped. Its items can't be deleted.")
		}
		return nil
	}),
```

All four run in the same transaction as the save, so an error undoes everything.

## Editing a join table

In a many-to-many relationship, the join table may have columns of its own. For example, a supplier has many products, with a delivery time for each. Pass the relationship and a function that returns the field to show as the label to `form.NewBelongsToManyRepeater`:

```go title="admin/suppliers.go" preview="A Products field with a card for Aria Wireless Headphones, marked as preferred, with a lead time of 5 days."
form.NewBelongsToManyRepeater(&s.Products, func(p *models.Product) *string { return &p.Name }).
	RelatedLabel("Product").
	Schema(func(supply *Supply) []form.Component {
		return []form.Component{
			form.NewToggle(&supply.Preferred),
			form.NewTextInput(&supply.LeadTimeDays).Suffix("days").MinValue(1),
		}
	}).
	Columns(2),
```

Each item starts with a select for the related record, and the same record can't appear twice. The fields in `Schema` belong to the join row. The panel doesn't start without `Schema`.

The `RelatedLabel` method names the select. The select offers the records that the related model's [resource](../resources/index.md) lets the user list.

When someone saves the form, Halogen updates the join rows to match the list, in the same transaction as the supplier. The items can't be reordered. If your team only needs to choose the records, use a [relationship select](relationship-select.md#many-to-many-relationships).

## Available methods

A repeater also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Repeater | `NewRepeater` | Edit a list in a JSON column. |
| Fields | `Schema` | Set the fields of an item. |
| Columns | `Columns` | Put the fields side by side. |
| Grid | `Grid` | Put the cards side by side. |
| Table | `Table`, `NewTableColumn` | Show each item as a row. |
| Table headings | `MarkAsRequired`, `HiddenHeaderLabel`, `WrapHeader`, `Alignment`, `Width` | Adjust a column of the table. |
| One field | `Simple` | Show one field without a card. |
| Space | `Compact` | Tighten the space around the fields. |
| Item label | `ItemLabel`, `ItemNumbers` | Name each card. |
| Add button | `AddActionLabel` | Change the button's text. |
| Insert | `AddBetween` | Add an item between two others. |
| Copy | `Cloneable` | Copy an item. |
| Default | `DefaultItems` | Start a new record with a few items. |
| Count | `MinItems`, `MaxItems` | Limit the number of items. |
| Processing | `MaxItemsForProcessing` | Limit the items that the server reads. |
| Different values | `Distinct` on a field | Refuse a value that another item has. |
| Order | `WithoutReordering`, `WithoutReorderingButtons` | Keep the items in place, or move them by their handles alone. |
| Folding | `Collapsible`, `Collapsed` | Fold the cards. |
| Confirmation | `RequiresDeleteConfirmation` | Ask before an item is deleted. |
| Fixed list | `WithoutAdding`, `WithoutDeleting` | Remove the add or delete buttons. |
| Item buttons | `ExtraItemActions` | Add buttons to each item. |
| Related records | `NewHasManyRepeater`, `OrderColumn` | Edit related records and keep their order. |
| Hooks | `AfterCreate`, `AfterSave`, `BeforeDelete`, `AfterDelete` | Run code as a related record is written. |
| Join table | `NewBelongsToManyRepeater`, `RelatedLabel` | Edit linked records and their join rows. |
