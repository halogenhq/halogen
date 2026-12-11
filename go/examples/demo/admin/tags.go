package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Tags is the topics that the editors curate and tag posts with: a list that
// searches and sorts them by name, and the form that names them.
func Tags() *halogen.Resource[models.Tag, models.User] {
	return halogen.NewResource[models.Tag, models.User]().
		Policy(halogen.Policy[models.Tag, models.User]{
			ViewAny: policies.ViewAnyTags,
			Create:  policies.CreateTag,
			Update:  policies.UpdateTag,
			Delete:  policies.DeleteTag,
		}).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Required().MaxLength(255),
				form.NewTextInput(&t.Handle).Required().MaxLength(255),
			)
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(
				table.NewTextColumn(&t.Name).Sortable().Searchable(),
				table.NewTextColumn(&t.Handle),
			)
		})
}
