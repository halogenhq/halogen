package admin

//#region actions/results/3
import (
	"context"
	"fmt"
	"io"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// DownloadPackingSlip hands the warehouse the order's packing slip, as CSV.
type DownloadPackingSlip struct{}

func (DownloadPackingSlip) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Packing slip").Icon(schema.IconDownload).Downloads()
}

func (DownloadPackingSlip) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (DownloadPackingSlip) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).With("product").Get(ctx)
	if err != nil {
		return nil, err
	}
	name := "packing-slip-" + order.Number + ".csv"

	return action.Download(name, func(w io.Writer) error {
		if _, err := fmt.Fprintf(w, "Order,%s\nShip to,%s\n\nQuantity,SKU\n", order.Number, order.ShippingCountry); err != nil {
			return err
		}
		for _, item := range items {
			sku := ""
			if item.Product != nil {
				sku = item.Product.SKU
			}
			if _, err := fmt.Fprintf(w, "%d,%s\n", item.Quantity, sku); err != nil {
				return err
			}
		}
		return nil
	}), nil
}

//#endregion actions/results/3
