package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Tags is the labels that products are tagged with. A tag is a name and its
// slug, so the list creates and edits them in its modal, with no page of
// their own.
func Tags() *halogen.Resource[models.Tag, models.User] {
	return halogen.NewResource[models.Tag, models.User]().
		Simple().
		Policy(halogen.Policy[models.Tag, models.User]{
			ViewAny: policies.ViewAnyTags,
			Create:  policies.CreateTag,
			Update:  policies.UpdateTag,
			Delete:  policies.DeleteTag,
		}).
		NavigationIcon(schema.IconTags).
		NavigationGroup(catalog).
		NavigationSort(3).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Required().MaxLength(255).Unique(),
				form.NewTextInput(&t.Slug).
					DeriveFrom(&t.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Unique(),
			)
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(table.NewTextColumn(&t.Name).Sortable().Searchable())
		})
}
