package admin

//#region panels/languages/10
import (
	"context"

	"go.laravel.com/lang"

	"shop/models"
)

// lowStock is "1 unit left" or "3 units left" in English, "Queda 1 unidad" or
// "Quedan 3 unidades" in Spanish.
func lowStock(ctx context.Context, units int) string {
	return lang.Choice(ctx, units, ":count unit left", ":count units left")
}

func sku(ctx context.Context, product *models.Product) string {
	return lang.Get(ctx, "SKU :code", "code", product.SKU)
}

//#endregion panels/languages/10
