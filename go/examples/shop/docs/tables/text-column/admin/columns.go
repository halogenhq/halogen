// Package admin holds the TextColumn examples for the Go guide.
package admin

import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/text-column/2

// InvalidDate shows the registration error for a date on a string.
func InvalidDate(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).DateTime())
}

//#endregion tables/text-column/2

//#region tables/text-column/4

// SortCodes orders SKUs by character.
func SortCodes(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Sortable().SortCollation(table.CollationBinary))
}

//#endregion tables/text-column/4

//#region tables/text-column/5

// FindNames searches the customer list by name.
func FindNames(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable())
}

//#endregion tables/text-column/5

//#region tables/text-column/6

// MatchCodes distinguishes case in SKUs.
func MatchCodes(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Searchable().WithoutSearchFolding())
}

//#endregion tables/text-column/6

//#region tables/text-column/7

// FindEmails gives email its own search box.
func FindEmails(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email).SearchableIndividually())
}

//#endregion tables/text-column/7

//#region tables/text-column/8

// FindPhones keeps phone searches separate.
func FindPhones(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Phone).SearchableIndividually().WithoutGlobalSearch())
}

//#endregion tables/text-column/8

//#region tables/text-column/9

// Destination shows where the order goes.
func Destination(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Description(&o.ShippingCountry))
}

//#endregion tables/text-column/9

//#region tables/text-column/10

// OrderNumber marks the number with a hash.
func OrderNumber(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Prefix("#"))
}

//#endregion tables/text-column/10

//#region tables/text-column/11

// Units counts the products on hand.
func Units(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Numeric(0).Suffix(" units"),
	)
}

//#endregion tables/text-column/11

//#region tables/text-column/12

// Shipment explains an absent shipping date.
func Shipment(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.ShippedAt).DateTime().Placeholder("Not shipped"))
}

//#endregion tables/text-column/12

//#region tables/text-column/13

// Contact supplies a fallback for a missing phone number.
func Contact(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Phone).Default("Not given"))
}

//#endregion tables/text-column/13

//#region tables/text-column/14

// ShortNote keeps the first 60 characters.
func ShortNote(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Limit(60))
}

//#endregion tables/text-column/14

//#region tables/text-column/15

// FirstWords keeps the first twelve words.
func FirstWords(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Words(12))
}

//#endregion tables/text-column/15

//#region tables/text-column/16

// FullNote lets the note use as many lines as it needs.
func FullNote(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Wrap())
}

//#endregion tables/text-column/16

//#region tables/text-column/17

// TwoLines limits notes to two lines.
func TwoLines(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).LineClamp(2))
}

//#endregion tables/text-column/17

//#region tables/text-column/18

// SmallCode fits the SKU in extra small type.
func SmallCode(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Size(schema.TextSizeXS))
}

//#endregion tables/text-column/18

//#region tables/text-column/19

// ProductName emphasizes the name.
func ProductName(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold))
}

//#endregion tables/text-column/19

//#region tables/text-column/20

// FixedWidth gives each character the same width.
func FixedWidth(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).FontFamily(schema.FontFamilyMono))
}

//#endregion tables/text-column/20

//#region tables/text-column/avatar

// People shows each customer's initials before the name.
func People(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Avatar())
}

//#endregion tables/text-column/avatar

//#region tables/text-column/21

// Country marks the destination with a pin.
func Country(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.ShippingCountry).Icon(schema.IconMapPin))
}

//#endregion tables/text-column/21

//#region tables/text-column/22

// CopyCode lets staff copy the SKU.
func CopyCode(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Copyable())
}

//#endregion tables/text-column/22

//#region tables/text-column/23

// ShippingCost explains what the total covers.
func ShippingCost(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Total).Money("USD").Tooltip("Shipping included"))
}

//#endregion tables/text-column/23

//#region tables/text-column/24

// Status presents the catalog status as a badge.
func Status(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Status).Badge())
}

//#endregion tables/text-column/24

//#region tables/text-column/25

// Market highlights the customer's country.
func Market(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Country).Badge().Color(schema.ColorInfo))
}

//#endregion tables/text-column/25

//#region tables/text-column/26

// Stages uses the status labels and colors.
func Stages(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Status).Badge().EnumLabels(models.OrderStatuses...).EnumColors(models.OrderStatuses...))
}

//#endregion tables/text-column/26

//#region tables/text-column/27

// Featured names both states of the home page flag.
func Featured(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Featured).Labels(
		table.ValueLabel(true, "Featured"),
		table.ValueLabel(false, "Not featured"),
	))
}

//#endregion tables/text-column/27

//#region tables/text-column/28

// ShippedTo shows the destination once the parcel has shipped.
func ShippedTo(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).DescriptionFunc(func(_ context.Context, order *models.Order) string {
		if order.ShippedAt == nil {
			return ""
		}
		return "Shipped to " + order.ShippingCountry
	}))
}

//#endregion tables/text-column/28

//#region tables/text-column/29

// DeliveryNote shows the note on the number.
func DeliveryNote(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).TooltipFunc(func(_ context.Context, order *models.Order) string {
		if order.Notes == nil {
			return ""
		}
		return *order.Notes
	}))
}

//#endregion tables/text-column/29

//#region tables/text-column/30

// LowStock distinguishes an empty shelf from a low one.
func LowStock(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Numeric(0).ColorFunc(func(product *models.Product) schema.Color {
			switch {
			case product.Stock == 0:
				return schema.ColorDanger
			case product.Stock > 0 && product.Stock < 10:
				return schema.ColorWarning
			default:
				return ""
			}
		}),
	)
}

//#endregion tables/text-column/30

//#region tables/text-column/31

// StatusIcon puts the icon of each status in its badge.
func StatusIcon(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Status).
		Badge().
		EnumLabels(models.OrderStatuses...).
		EnumIcons(models.OrderStatuses...))
}

//#endregion tables/text-column/31

//#region tables/text-column/icon-of-record

// NoteIcon marks an open order that has a note.
func NoteIcon(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).IconFunc(func(order *models.Order) schema.Icon {
		if order.Status.IsOpen() && order.Notes != nil {
			return schema.IconMessageSquare
		}

		return ""
	}))
}

//#endregion tables/text-column/icon-of-record

//#region tables/text-column/32

// Ship offers the row's shipping action in the status cell.
func Ship(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Status).Badge().Action[MarkAsShipped]())
}

//#endregion tables/text-column/32

//#region tables/text-column/33

// SelectableCode leaves clicks on the SKU to the browser.
func SelectableCode(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).WithoutClick())
}

//#endregion tables/text-column/33

// TranslatedSummary shows the summary in the selected language.
func TranslatedSummary(p *models.Product) *table.Table {
	return table.New(
		//#region tables/text-column/translated
		table.NewTextColumn(&p.Summary).Translatable(),
	//#endregion tables/text-column/translated
	)
}
