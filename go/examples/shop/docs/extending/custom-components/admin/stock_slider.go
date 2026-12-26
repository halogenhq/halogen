package admin

//#region extending/custom-components/11
import (
	"context"
	"fmt"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// StockBounds is the stock that a slider of two thumbs keeps, in units.
type StockBounds struct {
	Min int `json:"min"`
	Max int `json:"max"`
}

// StockSliderProps is what the slider receives besides the filter's props.
type StockSliderProps struct {
	// Most is the slider's end, the most units that a shelf holds.
	Most int `json:"most"`
}

// StockBetween keeps the products whose stock lies between the slider's
// thumbs.
func StockBetween() *table.CustomFilter[StockBounds] {
	return table.NewCustomFilter[StockBounds]("stock", "StockSlider").
		Props(StockSliderProps{Most: 100}).
		Label("Stock").
		QueryFunc(func(_ context.Context, query *model.Builder[models.Product], _ *models.User, bounds *StockBounds) (*model.Builder[models.Product], error) {
			return query.Where("stock", ">=", bounds.Min).Where("stock", "<=", bounds.Max), nil
		}).
		IndicatorsFunc(func(_ context.Context, bounds *StockBounds) []*table.Indicator {
			label := fmt.Sprintf("%d to %d units", bounds.Min, bounds.Max)
			return []*table.Indicator{table.NewIndicator(label).Removable()}
		})
}

// FilteredProducts offers the slider above the list.
func FilteredProducts(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Searchable()).Filters(StockBetween())
}

//#endregion extending/custom-components/11
