package admin

import (
	"context"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// HeadingInfolist shows the name alone and keeps its label for screen readers.
func HeadingInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/hidden-label
		entries.NewTextEntry(&p.Name).HiddenLabel(),
		//#endregion infolists/entries/hidden-label
	)
}

//#region infolists/entries/inline-label

// InlineLabelsInfolist puts the labels beside the price and the stock.
func InlineLabelsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Price).Money("USD").InlineLabel(),
		entries.NewTextEntry(&p.Stock).Numeric(0).InlineLabel(),
	)
}

//#endregion infolists/entries/inline-label

// StockHelpInfolist says when the shop reorders.
func StockHelpInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/helper-text
		entries.NewTextEntry(&p.Stock).
			Numeric(0).
			HelperText("Reordered below 10 units."),
		//#endregion infolists/entries/helper-text
	)
}

// StockTooltipInfolist explains the stock on hover.
func StockTooltipInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/tooltip
		entries.NewTextEntry(&p.Stock).
			Numeric(0).
			Tooltip("Units on the warehouse's shelf"),
		//#endregion infolists/entries/tooltip
	)
}

// NoteTooltipInfolist shows an order's note on hover.
func NoteTooltipInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/tooltip-of-record
		entries.NewTextEntry(&o.Number).
			TooltipFunc(func(_ context.Context, order *models.Order) string {
				if order.Notes == nil {
					return ""
				}

				return *order.Notes
			}),
		//#endregion infolists/entries/tooltip-of-record
	)
}
