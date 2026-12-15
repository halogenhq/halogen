package admin

//#region forms/text-input/23
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// GeneratedSlugForm places a button in the slug's box that fills it from
// the name again, in the browser.
func GeneratedSlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Slug).SuffixAction(
			action.NewSetClientAction("Generate from name", &p.Slug, &p.Name, schema.DeriveTransformSlug).
				Icon(schema.IconWandSparkles),
		),
	)
}

//#endregion forms/text-input/23
