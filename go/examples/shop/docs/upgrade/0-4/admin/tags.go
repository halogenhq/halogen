package admin

//#region upgrade/0-4/user-type
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

// Tags is the labels that products are tagged with.
func Tags() *Resource[models.Tag] {
	return panels.NewResource[models.Tag]().
		Simple().
		Policy(Policy[models.Tag]{
			ViewAny: policies.ViewAnyTags,
			Create:  policies.CreateTag,
			Update:  policies.UpdateTag,
			Delete:  policies.DeleteTag,
		}).
		Form(func(t *models.Tag) *form.Form {
			return form.New(form.NewTextInput(&t.Name).Required(), form.NewTextInput(&t.Slug).Required())
		}).
		Table(func(t *models.Tag) *table.Table { return table.New(table.NewTextColumn(&t.Name)) })
}

//#endregion upgrade/0-4/user-type
