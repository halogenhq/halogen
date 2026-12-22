// Package admin holds the samples of the page "Translatable Fields"
// (docs/forms/translatable-fields.md) that Shop's own form doesn't show.
package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/translatable-fields/required-locales

// TranslatedSummaryForm asks for the summary in both of the shop's languages.
func TranslatedSummaryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Summary).Translatable().RequiredLocales("en", "vi"),
	)
}

//#endregion forms/translatable-fields/required-locales

//#region forms/translatable-fields/expression

// FeaturedSummaryForm offers to feature a product once it has a summary.
func FeaturedSummaryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Summary).Translatable(),
		form.NewToggle(&p.Featured).VisibleWhen(form.Field(&p.Summary).Filled()),
	)
}

//#endregion forms/translatable-fields/expression
