package admin

//#region panels/notifications/toasts-2
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// WarnOutOfStock is the products' AfterSave hook: it warns the user who
// saves an active product that has no stock left.
func WarnOutOfStock(ctx context.Context, product *models.Product) error {
	if product.Status != models.ProductStatusActive || product.Stock > 0 {
		return nil
	}

	return halogen.NewNotification(product.Name + " is out of stock").
		Body("The store shows it as sold out until you restock it.").
		Status(schema.StatusWarning).
		Send(ctx)
}

//#endregion panels/notifications/toasts-2
