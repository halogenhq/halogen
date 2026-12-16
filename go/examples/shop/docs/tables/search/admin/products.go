package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/search/5

// CodesTable finds a product by its SKU as it is spelled.
func CodesTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.SKU).Searchable().WithoutSearchFolding(),
	)
}

//#endregion tables/search/5

//#region tables/search/10

// ProductsTable lists the products that the words describe best first.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Searchable(&p.Name, &p.Description).
		SearchMode(schema.SearchModeFullText).
		SearchLanguage("english")
}

//#endregion tables/search/10

//#region tables/search/stored-vector

// StoredProductsTable ranks the products by their stored words.
func StoredProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Searchable(&p.Name, &p.Description).
		SearchMode(schema.SearchModeFullText).
		SearchLanguage("english").
		SearchVector()
}

//#endregion tables/search/stored-vector

// EngineTable searches the products' search engine, whose model the
// application doesn't list.
func EngineTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Searchable()).SearchMode(schema.SearchModeEngine)
}
