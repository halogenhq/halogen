package admin

import (
	"context"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// StockInfolist shows the units in stock.
func StockInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/5
		entries.NewTextEntry(&p.Stock).Numeric(0).Suffix(" units"),
		//#endregion infolists/text-entry/5
	)
}

//#region infolists/text-entry/6

// ShortNameInfolist cuts the name after ten characters.
func ShortNameInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Name).Limit(10))
}

//#endregion infolists/text-entry/6

//#region infolists/text-entry/7

// TwoWordsInfolist cuts the name after two words.
func TwoWordsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Name).Words(2))
}

//#endregion infolists/text-entry/7

// HeadlineInfolist shows the name as a heading.
func HeadlineInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/9
		entries.NewTextEntry(&p.Name).
			Size(schema.TextSizeLG).
			Weight(schema.FontWeightSemibold),
		//#endregion infolists/text-entry/9
	)
}

// SKUInfolist shows the SKU in the monospaced font, with a copy button.
func SKUInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/10
		entries.NewTextEntry(&p.SKU).
			Label("SKU").
			FontFamily(schema.FontFamilyMono).
			Copyable(),
		//#endregion infolists/text-entry/10
	)
}

//#region infolists/text-entry/15

// GreenNameInfolist shows the name in green.
func GreenNameInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Name).Color(schema.ColorSuccess))
}

//#endregion infolists/text-entry/15

// StockColorInfolist tells an empty shelf from a low one.
func StockColorInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/color-of-record
		entries.NewTextEntry(&p.Stock).
			Numeric(0).
			ColorFunc(func(product *models.Product) schema.Color {
				switch {
				case product.Stock == 0:
					return schema.ColorDanger
				case product.Stock < 10:
					return schema.ColorWarning
				default:
					return ""
				}
			}),
		//#endregion infolists/text-entry/color-of-record
	)
}

//#region infolists/text-entry/24

// PriceInfolist shows the price with two decimal places.
func PriceInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Price).Numeric(2))
}

//#endregion infolists/text-entry/24

// KeywordsInfolist shows the keywords, stored in one string, as badges.
func KeywordsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/30
		entries.NewTextEntry(&p.Keywords).
			Separator(",").
			Badge().
			Placeholder("No keywords"),
		//#endregion infolists/text-entry/30
	)
}

// DescriptionInfolist shows the description's HTML across the grid.
func DescriptionInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/32
		entries.NewTextEntry(&p.Description).
			HTML().
			Placeholder("Not written yet").
			ColumnSpanFull(),
		//#endregion infolists/text-entry/32
	)
}

// CategoryInfolist names the product's category.
func CategoryInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/33
		entries.NewTextEntry(&p.Category.Name).
			Label("Category"),
		//#endregion infolists/text-entry/33
	)
}

// MarginInfolist shows what the shop earns on a product to whom may see its
// cost.
func MarginInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/35
		entries.NewComputedTextEntry("margin", func(_ context.Context, product *models.Product) *numeric.Decimal {
			if product.Cost == nil {
				return nil
			}
			return new(product.Price.Sub(*product.Cost))
		}).
			Money("USD").
			Placeholder("No cost set").
			VisibleFor(policies.ViewProductCost),
		//#endregion infolists/text-entry/35
	)
}

// IllustratedDescriptionInfolist reads the images of the description from the bucket.
func IllustratedDescriptionInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/attachments
		entries.NewTextEntry(&p.Description).
			HTML().
			FileAttachmentsDisk("s3").
			FileAttachmentsVisibility(schema.FileVisibilityPublic),
		//#endregion infolists/text-entry/attachments
	)
}

// TranslatedSummaryInfolist shows the summary in the selected language.
func TranslatedSummaryInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/translated
		entries.NewTextEntry(&p.Summary).Translatable(),
		//#endregion infolists/text-entry/translated
	)
}

// DozensInfolist counts the stock in dozens.
func DozensInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/divided
		entries.NewTextEntry(&p.Stock).
			Numeric(1).
			DivideBy(12).
			Suffix(" dozen"),
		//#endregion infolists/text-entry/divided
	)
}
