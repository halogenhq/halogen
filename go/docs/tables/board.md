# Board

Show records as cards in columns, and let your team move them from one to another.

## Introduction

A board shows your records as cards, with a column for each status. Your team sees how many orders wait to be packed, and moves a card to the next column when one is done. Pass a board of the status to the table's `Board` method:

```go title="admin/orders.go" preview="Eight orders as cards in the columns Pending, Processing, Shipped, Delivered and Cancelled, each column with its count."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders moves orders between the columns of a board.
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
				form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).CardTitle(),
				table.NewTextColumn(&o.ShippingCountry).CardBadge(),
				table.NewTextColumn(&o.Total).Money("USD").CardMeta(),
			).Board(table.NewBoard(&o.Status).Columns(models.OrderStatuses...))
		})
}

```

The list still opens as rows. Your team chooses **Board** in the toolbar, or under **Display** where the list is narrow. A [saved view](tabs-and-saved-views.md#saved-views) remembers the choice. To link to the board, add `?layout=board` to the address of the list.

The heading of a column counts its records, and more cards load as someone scrolls down.

The search, the filters and the tabs apply to the board too. If someone filters by the status itself with a [select filter](filters.md#select-filter), the board shows only the columns they chose.

## Choosing the columns

Pass a pointer to the field to `table.NewBoard`, and the values to `Columns` in the order you want them. The field may hold text or a number. A board without any columns stops the panel from starting.

If your team only cares about open orders, you may show those columns alone using `Columns`:

```go title="admin/orders.go" preview="Orders in three columns, Pending, Processing and Shipped."

// OpenOrdersTable leaves out the orders that are delivered or cancelled.
func OpenOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).Columns(
			models.OrderStatusPending,
			models.OrderStatusProcessing,
			models.OrderStatusShipped,
		))
}

```

An order with another status is still in the rows, but not on the board.

If the field may be empty, the records without a value have a column of their own, before the others.

### Using a related record

You may also give each related record a column, such as each category of your products. Pass the foreign key and the name of the category to `Relationship`:

```go title="admin/products.go" preview="Five products in the columns Bags, Headphones and Lighting."

// ProductsTable has a column for each category.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Board(table.NewBoard(&p.CategoryID).Relationship(&p.Category, &p.Category.Name))
}

```

The categories need a resource in the panel, and the user sees the ones that it lets them list. By default, the board shows the first 50 by name. You may change this number using the `OptionsLimit` method.

## Styling the headings

To tell the columns apart, you may give each heading a colored dot. The `EnumColors` method reads the colors of the enum:

```go title="admin/orders.go" preview="Five columns with a colored dot before each heading, from amber for Pending to red for Cancelled."

// ColoredOrdersTable colors the heading of each status.
func ColoredOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).
			Columns(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...))
}

```

The [enums page](../resources/enums.md#choosing-the-colors) shows how to give each status a color. To color some values only, pass pairs such as `table.ValueColor(models.OrderStatusPending, schema.ColorWarning)` to `Colors`.

If you prefer icons, use `EnumIcons`:

```go title="admin/orders.go" preview="Five columns with a gray icon before each heading, such as a clock for Pending and a truck for Shipped."

// PicturedOrdersTable shows an icon in the heading of each status.
func PicturedOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).
			Columns(models.OrderStatuses...).
			EnumIcons(models.OrderStatuses...))
}

```

If you use both, the icon takes the place of the dot and shows its color.

## What a card shows

A card shows the table's columns, except the one that the board groups by. You may [choose what appears on a card](columns.md#cards) and where. Its menu holds every action of the record. To tint a card by its record, [color its row](layout.md#coloring-a-row).

To save space, a card leaves out the label of a value that is clear without it, such as a name. It keeps the label of a plain number, of an icon, and of two values that look alike, such as two dates.

A date appears as its day and month, with the year if it isn't this one. Your team may hover over it to read the whole date and time. On a touch screen, they find both on the record's page or in the rows. If you give the date a [format of its own](text-column.md#time), the card uses that format.

## Moving cards

Your team may move a card in three ways:

- Drag it to another column. On a touch screen, drag it by its handle.
- Open the menu on the card and choose a column under **Move to**.
- [Go to the card with the arrow keys](#using-the-keyboard) and press Tab until its handle has the focus. Space picks the card up, the arrow keys move it, Space puts it down and Escape returns it.

A move saves the value like an [editable column](editable-columns.md#saving-a-change). This means that:

- the form needs a field for the same value, or the panel doesn't start
- the field's rules check the value
- the user needs the `Update` ability for the record

If the server refuses the move, the card goes back and the user reads why. A user who may not update an order can't drag its card, and has no **Move to** in its menu.

If the search, the tab or a filter leaves out the moved record, its card disappears and a message says where it went.

### Refusing a move

Some moves may be wrong even for a user who can edit the order. For example, only an admin should reopen an order that has been delivered. You may refuse a move using `CanMoveFunc`. Your function receives the record, the old value, the new value and the user:

```go title="admin/orders.go"

// GuardedOrdersTable lets only an admin reopen a delivered order.
func GuardedOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).
			Columns(models.OrderStatuses...).
			CanMoveFunc(reopen))
}

func reopen(_ context.Context, user *models.User, _ *models.Order, from, _ models.OrderStatus) error {
	if from == models.OrderStatusDelivered && user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin reopens a delivered order.")
	}

	return nil
}

```

Halogen asks the policy first, then this function. It also asks the function when someone changes the status in a [select column](editable-columns.md#select-column).

:::warning
Halogen doesn't ask this function when someone saves the edit form. If the rule must hold there too, put it in the policy.
:::

## Using the keyboard

Press Tab to enter the board. The focus lands on a card, and the arrow keys take it from there:

| Keys | What happens |
|---|---|
| Up, Down | Moves to the card above or below. |
| Left, Right | Moves to the nearest card of the next column that has any. |
| `Home`, `End` | Moves to the first or last card of the column. |
| `Enter` | Opens the record. |
| Space, `X` | Selects the card, if the table has actions for selected records. |
| Tab | Moves to the link, the menu and the handle of the card. |

Tab skips the controls of the cards that don't have the focus. The [keyboard shortcuts](../actions/index.md#adding-a-keyboard-shortcut) of your actions run on the focused card too.

A screen reader announces the heading of each column, and the title and facts of each card.

## Selecting cards

If the table has [actions for selected records](../resources/listing-records.md#choosing-actions-for-a-row-or-selection), each card has a checkbox, which appears as the pointer reaches the card. On a touch screen, choose **Select** in the menu of the first card.

A bar with the actions then appears below the cards. From there, your team may also select every card that the board shows, then every record that matches the list.

## Ordering the cards

The cards follow the sort of the list. If the table is [reorderable](reordering.md), your team may also drag a card up or down in its column. This works while nobody has sorted the list in another way.

Such a board needs a column for every value.

Since each column loads its own cards, a board can't be combined with [cursor pagination or infinite scrolling](sorting-and-pagination.md#paginating-large-tables).

## Available methods

| Option | Method | Does |
|---|---|---|
| Board | `Board` on the table | Offer a board beside the rows. |
| Value | `NewBoard` | Choose the value that a card's column stands for. |
| Columns | `Columns` | Choose the values that have a column, and their order. |

| Related record | `Relationship` | Give each related record a column. |
| Number of related records | `OptionsLimit` | Change how many related records have a column. |
| Colors | `Colors`, `EnumColors`, `ValueColor` | Color the headings. |
| Icons | `Icons`, `EnumIcons`, `ValueIcon` | Show an icon in the headings. |
| Moves | `CanMoveFunc` | Allow or refuse a move. |
