// Package admin holds the sample of the Go edition's page "CodeEntry"
// (docs/go/infolists/code-entry.md) that a panel's package holds.
package admin

//#region infolists/code-entry/1
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StructuredDataInfolist shows the JSON-LD that a product's store page adds
// for search engines, highlighted, with a button that copies it.
func StructuredDataInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewCodeEntry(&p.StructuredData).
			Label("Structured data").
			Language(schema.LanguageJSON).
			Copyable().
			Placeholder("None").
			ColumnSpanFull(),
	)
}

//#endregion infolists/code-entry/1
