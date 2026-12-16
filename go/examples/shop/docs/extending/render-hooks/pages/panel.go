package admin

//#region extending/render-hooks/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which notes under the heading of a
// product's create and edit pages that its prices include sales tax.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(products).
		RenderHooks(
			PriceNote(schema.RenderHookPageHeaderHeadingAfter).
				Props(PriceNoteProps{Text: "Prices include sales tax."}).
				Resources(products).
				Pages(schema.PageComponentResourcesCreate, schema.PageComponentResourcesEdit),
		).
		AssetModules(
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("PriceNote"),
		)
}

//#endregion extending/render-hooks/3

var panels = halogen.For[models.User]()
