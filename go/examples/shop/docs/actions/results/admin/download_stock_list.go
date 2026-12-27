package admin

//#region actions/results/download-list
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

// DownloadStockList downloads how many of each product are left, as CSV.
type DownloadStockList struct{}

func (DownloadStockList) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Stock list").Icon(schema.IconDownload).Downloads()
}

func (DownloadStockList) Authorize(context.Context, *models.User) error {
	return nil
}

func (DownloadStockList) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	products, err := model.Query[models.Product]().OrderBy("sku").Get(ctx)
	if err != nil {
		return nil, err
	}

	return action.Download("stock-list.csv", func(w io.Writer) error {
		rows := [][]string{{"SKU", "Stock"}}
		for _, product := range products {
			rows = append(rows, []string{product.SKU, strconv.Itoa(int(product.Stock))})
		}
		return csv.NewWriter(w).WriteAll(rows)
	}), nil
}

//#endregion actions/results/download-list
