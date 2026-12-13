// Package listeners handles the stock change in Server events.
package listeners

//#region reference/events/1
import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

// All keeps the home page in step with changes to stock.
var All = []laravel.Listener{laravel.ListenAtDispatch(UnfeatureSoldOut)}

// UnfeatureSoldOut removes a sold-out product from the home page.
func UnfeatureSoldOut(ctx context.Context, e halogen.RecordUpdated) error {
	stock, changed := e.Change("stock")
	if e.Resource != "products" || !changed || string(stock.New) != "0" {
		return nil
	}
	_, err := model.Query[models.Product]().WhereEq("id", e.Key).WhereEq("featured", true).
		Update(ctx, db.Values{"featured": false})
	return err
}

//#endregion reference/events/1
