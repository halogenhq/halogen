package admin

//#region extending/render-hooks/5
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which counts the order lines of the
// product under the heading of its edit page.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(products).
		RenderHooks(
			ProductSales(schema.RenderHookPageHeaderHeadingAfter).
				PropsFunc(productSales).
				Resources(products).
				Pages(schema.PageComponentResourcesEdit),
		).
		AssetModules(
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("ProductSales"),
		)
}

// productSales counts the order lines that hold the page's product, and
// none on a page without one.
func productSales(ctx context.Context, _ *models.User, page halogen.HookPage) (any, error) {
	product, ok := page.RecordKey.(int64)
	if !ok {
		return ProductSalesProps{}, nil
	}
	lines, err := model.Query[models.OrderItem]().Where("product_id", "=", product).Count(ctx)
	if err != nil {
		return nil, err
	}

	return ProductSalesProps{OrderLines: lines}, nil
}

//#endregion extending/render-hooks/5

var panels = halogen.For[models.User]()
