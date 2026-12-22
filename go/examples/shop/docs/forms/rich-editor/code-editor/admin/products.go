// Package admin holds the samples of the page "Code Editor"
// (docs/forms/code-editor.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// CodeForm writes a product's structured data as plain code.
func CodeForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/code-editor-1
		form.NewCodeEditor(&p.StructuredData),
		//#endregion forms/rich-editor/code-editor-1
	)
}

// JSONForm writes a product's structured data as JSON.
func JSONForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/code-editor-language
		form.NewCodeEditor(&p.StructuredData).Language(schema.LanguageJSON),
		//#endregion forms/rich-editor/code-editor-language
	)
}

// StructuredDataForm starts a new product's structured data with its
// vocabulary.
func StructuredDataForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/code-editor-3
		form.NewCodeEditor(&p.StructuredData).
			Language(schema.LanguageJSON).
			Default(`{ "@context": "https://schema.org" }`),
		//#endregion forms/rich-editor/code-editor-3
	)
}
