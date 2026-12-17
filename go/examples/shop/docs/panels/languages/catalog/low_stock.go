package admin

//#region panels/languages/10
import "context"

// lowStock is "1 unit left" or "3 units left" in English, "Queda 1 unidad" or
// "Quedan 3 unidades" in Spanish.
func lowStock(ctx context.Context, units int) string {
	return Text.MessageCount(ctx, ShopTextLowStock, units, nil)
}

//#endregion panels/languages/10
