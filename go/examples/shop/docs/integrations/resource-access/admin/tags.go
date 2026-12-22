package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

var panels = halogen.For[models.User]()

// TagsManager holds the tags of a product, which its page attaches and detaches.
func TagsManager() *halogen.RelationManager[models.Product, models.Tag, models.User] {
	return panels.NewRelationManager(func(p *models.Product) *[]models.Tag { return &p.Tags }).
		RecordTitleAttribute(func(t *models.Tag) *string { return &t.Name }).
		Form(func(t *models.Tag) *form.Form { return form.New(form.NewTextInput(&t.Name).Required()) }).
		Table(func(t *models.Tag) *table.Table { return table.New(table.NewTextColumn(&t.Name)) }).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDetachAction())
}

func taggable() *Resource[models.Product] {
	//#region integrations/resource-access/relationships
	return Products().
		RelationManagers(TagsManager()).
		AI(func(p *models.Product) *ai.Access {
			return ai.NewReadAccess().RelationManager(&p.Tags)
		})
	//#endregion integrations/resource-access/relationships
}
