package admin

//#region actions/results/download-selection
import (
	"context"
	"encoding/csv"
	"io"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// DownloadPickingList lists what to fetch for the selected orders, as CSV.
type DownloadPickingList struct{}

func (DownloadPickingList) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Picking list").Icon(schema.IconDownload).Downloads()
}

func (DownloadPickingList) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (DownloadPickingList) Handle(ctx context.Context, orders []*models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	rows := [][]string{{"Order", "SKU", "Quantity"}}
	for _, order := range orders {
		items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).With("product").Get(ctx)
		if err != nil {
			return nil, err
		}
		for _, item := range items {
			if item.Product != nil {
				rows = append(rows, []string{order.Number, item.Product.SKU, strconv.Itoa(int(item.Quantity))})
			}
		}
	}
	if len(rows) == 1 {
		return action.Danger("These orders have no items."), nil
	}

	return action.Download("picking-list.csv", func(w io.Writer) error {
		return csv.NewWriter(w).WriteAll(rows)
	}), nil
}

//#endregion actions/results/download-selection
