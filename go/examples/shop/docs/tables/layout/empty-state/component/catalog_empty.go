// Package admin holds the empty list's own component of the page "Design the
// empty state" (docs/tables/layout.md).
package admin

import "halogenhq.dev/halogen/table"

//#region tables/layout/empty-state-3

// CatalogEmptyProps is what the CatalogEmpty component receives as props.
type CatalogEmptyProps struct {
	// GuideURL is where the guide to setting up the catalog lives.
	GuideURL string `json:"guideUrl"`
}

//#endregion tables/layout/empty-state-3

// EmptyCatalog draws the empty product list with the CatalogEmpty
// component.
func EmptyCatalog(t *table.Table) *table.Table {
	//#region tables/layout/empty-state-4
	return t.EmptyState("CatalogEmpty", CatalogEmptyProps{
		GuideURL: "https://help.example.com/catalog",
	})
	//#endregion tables/layout/empty-state-4
}
