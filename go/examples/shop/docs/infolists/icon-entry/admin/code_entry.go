package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StructuredDataInfolist shows the JSON that a store page adds for search engines.
func StructuredDataInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/code-entry-1
		entries.NewCodeEntry(&p.StructuredData).Language(schema.LanguageJSON),
		//#endregion infolists/icon-entry/code-entry-1
	)
}

// CopyableStructuredDataInfolist adds a button that copies the JSON.
func CopyableStructuredDataInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/code-and-key-value-entries/copyable
		entries.NewCodeEntry(&p.StructuredData).
			Language(schema.LanguageJSON).
			Copyable(),
		//#endregion infolists/code-and-key-value-entries/copyable
	)
}
