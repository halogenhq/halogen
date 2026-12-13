package admin

//#region panels/languages/10
import (
	"context"
	"strconv"
)

// lowStock is "3 left" in English, "Quedan 3" in Spanish.
func lowStock(ctx context.Context, units int) string {
	return Text.MessageWith(ctx, ShopTextLowStock, map[string]string{"count": strconv.Itoa(units)})
}

//#endregion panels/languages/10
