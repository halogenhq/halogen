# Enums

Give each value of an enum a label, a color, an icon and a description, and show them across the panel.

## Introduction

Many columns hold one of a few values, such as the status of an order. If you write those values as an enum, each one may bring its own label, color and icon. You choose them once, and your forms, tables and charts show them alike:

```go title="models/order.go"

import "halogenhq.dev/halogen/schema"

// OrderStatus is where an order is on its way to the customer.
type OrderStatus string

// The statuses of an order.
const (
	OrderStatusPending    OrderStatus = "pending"
	OrderStatusProcessing OrderStatus = "processing"
	OrderStatusShipped    OrderStatus = "shipped"
	OrderStatusDelivered  OrderStatus = "delivered"
	OrderStatusCancelled  OrderStatus = "cancelled"
)

// OrderStatuses are the statuses, in the order the panel lists them.
var OrderStatuses = []OrderStatus{
	OrderStatusPending, OrderStatusProcessing, OrderStatusShipped, OrderStatusDelivered, OrderStatusCancelled,
}

// Label returns the status as the panel shows it.
func (s OrderStatus) Label() string {
	return map[OrderStatus]string{
		OrderStatusPending:    "Pending",
		OrderStatusProcessing: "Processing",
		OrderStatusShipped:    "Shipped",
		OrderStatusDelivered:  "Delivered",
		OrderStatusCancelled:  "Cancelled",
	}[s]
}

// Color returns the color of the status.
func (s OrderStatus) Color() schema.Color {
	return map[OrderStatus]schema.Color{
		OrderStatusPending:    schema.ColorWarning,
		OrderStatusProcessing: schema.ColorInfo,
		OrderStatusShipped:    schema.ColorPrimary,
		OrderStatusDelivered:  schema.ColorSuccess,
		OrderStatusCancelled:  schema.ColorDanger,
	}[s]
}

// Icon returns the icon of the status.
func (s OrderStatus) Icon() schema.Icon {
	return map[OrderStatus]schema.Icon{
		OrderStatusPending:    schema.IconClock,
		OrderStatusProcessing: schema.IconPackage,
		OrderStatusShipped:    schema.IconTruck,
		OrderStatusDelivered:  schema.IconPackageCheck,
		OrderStatusCancelled:  schema.IconCircleX,
	}[s]
}

```

Halogen looks for the methods `Label`, `Color` and `Icon`, and you only need the ones that you use. Go can't list the constants of a type, so keep them in a slice such as `OrderStatuses`.

A list may then show the status in a badge:

```go title="admin/orders.go" preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."

// Stages uses the status labels and colors.
func Stages(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Status).Badge().EnumLabels(models.OrderStatuses...).EnumColors(models.OrderStatuses...))
}

```

## Writing the labels

The `Label` method returns the words that your team sees:

```go title="models/customer.go"

// Label returns the channel as the panel shows it.
func (c ContactChannel) Label() string {
	switch c {
	case ContactChannelSMS:
		return "SMS"
	case ContactChannelPhone:
		return "Phone"
	default:
		return "Email"
	}
}

```

The label is only what people read. The database, the form and the address of a filtered list hold the value, such as `sms`, so you may change a label at any time.

If your panel has several languages, write the labels in English and put their translations in your [language files](../panels/languages.md#translating-your-own-texts).

## Choosing the colors

The `Color` method returns a `schema.Color` for each value, such as `schema.ColorSuccess`.

A badge, a toggle button and the heading of a [board](../tables/board.md) show the color:

```go title="admin/orders.go" preview="Five columns with a colored dot before each heading, from amber for Pending to red for Cancelled."

// ColoredOrdersTable colors the heading of each status.
func ColoredOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).
			Columns(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...))
}

```

Choose a color for what it means, such as red for a cancelled order. The [appearance page](../panels/appearance.md#colors) says what each of them is for.

## Choosing the icons

The `Icon` method returns a `schema.Icon` for each value, such as `schema.IconTruck`.

Here, the page of a customer shows how they may be contacted:

```go title="admin/customers.go" preview="A mail icon beside Email and a speech bubble beside SMS."

// ContactChannelsInfolist lets the channels' icons wrap.
func ContactChannelsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&c.ContactChannels).
			EnumIcons(models.ContactChannels...).
			EnumLabels(models.ContactChannels...).
			Wrap(),
	)
}

```

## Adding descriptions

If a label isn't enough, a [select](../forms/select.md#adding-descriptions), a [radio](../forms/radio.md#adding-descriptions) and a [checkbox list](../forms/checkbox-list.md) may show a line of text under each option. Keep the texts beside the enum, by value:

```go title="models/customer.go"

// NewsletterDescriptions returns what each newsletter sends, by its value,
// as a choice's descriptions take them.
func NewsletterDescriptions() map[string]string {
	return map[string]string{
		string(NewsletterNewArrivals): "The products added to the catalog each week.",
		string(NewsletterOffers):      "Sales and coupons, a few times a month.",
		string(NewsletterBackInStock): "A product the customer looked at is in stock again.",
	}
}

```

Pass them to the field using its `Descriptions` method:

```go title="admin/customers.go" preview="An open Newsletters select with a line of text under each newsletter."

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

## What reads an enum

Name each part that you want to show, and pass the constants, as in `EnumColors(models.OrderStatuses...)`. The options appear in the order you pass them.

| Where | In code | Shows |
|---|---|---|
| [Select](../forms/select.md) | `EnumOptions`, `EnumIcons` | Label, icon |
| [Radio](../forms/radio.md) | `EnumOptions`, `EnumIcons` | Label, and the icon on cards |
| [Checkbox list](../forms/checkbox-list.md) | `EnumOptions`, `EnumIcons` | Label, and the icon on cards |
| [Toggle buttons](../forms/toggle-buttons.md) | `EnumOptions`, `EnumColors`, `EnumIcons` | Label, color, icon |
| [Text column](../tables/text-column.md) | `EnumLabels`, `EnumColors`, `EnumIcons` | Label, color, icon |
| [Icon column](../tables/icon-column.md) | `EnumLabels`, `EnumColors`, `EnumIcons` | Label, color, icon |
| [Text entry](../infolists/text-entry.md) | `EnumLabels`, `EnumColors`, `EnumIcons` | Label, color, icon |
| [Icon entry](../infolists/icon-entry.md) | `EnumLabels`, `EnumColors`, `EnumIcons` | Label, color, icon |
| [Select column](../tables/editable-columns.md) | `EnumOptions` | Label |
| [Select filter](../tables/filters.md#select-filter) | `EnumOptions` | Label |
| [Query builder](../tables/query-builder.md) | `EnumOptions` | Label |
| [Grouping](../tables/grouping.md#naming-each-group) | `EnumLabels` | Label |
| [Board](../tables/board.md) | `Columns`, `EnumColors`, `EnumIcons` | Label, color, icon |
| [Partition chart](../widgets/charts.md) | `EnumOptions` | Label |
