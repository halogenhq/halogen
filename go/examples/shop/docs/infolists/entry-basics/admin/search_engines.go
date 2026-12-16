package admin

//#region infolists/entry-basics/17
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SearchEnginesInfolist sends the product's name with the page, and what
// search engines read of it once its section shows.
func SearchEnginesInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ColumnSpanFull(),
		form.NewSection("Search engines").Lazy().Collapsible().Schema(
			entries.NewTextEntry(&p.Keywords).Separator(",").Badge(),
			entries.NewCodeEntry(&p.StructuredData).Language(schema.LanguageJSON),
		),
	)
}

//#endregion infolists/entry-basics/17
