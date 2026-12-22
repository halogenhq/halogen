package samples

import (
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	translatable "shop/docs/forms/translatable-fields/admin"
	"shop/models"
)

func TestEachTranslatableFormBoots(t *testing.T) {
	for name, build := range map[string]func(p *models.Product) *form.Form{
		"required locales": translatable.TranslatedSummaryForm, "expression": translatable.FeaturedSummaryForm,
	} {
		t.Run(name, func(t *testing.T) {
			serve(t, panels.NewResource[models.Product]().Policy(allowed[models.Product]()).WithoutCreatePage().Form(build).
				Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }))
		})
	}
}
