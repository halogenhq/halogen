package admin

import (
	"context"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// TeamPreferences shows the language and time zone of each team member.
func TeamPreferences(u *models.User) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-team
		table.NewTextColumn(&u.Locale).LanguageName(),
		table.NewTextColumn(&u.Timezone).TimeZoneName(),
	//#endregion tables/text-column/text-formatting-team
	)
}

// OrderCurrency names the currency used for orders.
func OrderCurrency(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-currency
		table.NewComputedTextColumn("currency", func(_ context.Context, _ *models.Order) string { return "USD" }).CurrencyName(),
	//#endregion tables/text-column/text-formatting-currency
	)
}
