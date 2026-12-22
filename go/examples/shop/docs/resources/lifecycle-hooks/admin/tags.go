package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region resources/lifecycle-hooks/save

func updateSlugs(tags *halogen.Resource[models.Tag, models.User]) {
	tags.SaveRecordFunc(func(ctx context.Context, tag *models.Tag, values db.Values) error {
		if name, ok := values["name"].(string); ok {
			values["slug"] = str.Slug(name)
		}
		return model.Update(ctx, tag, values)
	})
}

//#endregion resources/lifecycle-hooks/save

//#region resources/lifecycle-hooks/manager

func tagsManager() *halogen.RelationManager[models.Product, models.Tag, models.User] {
	return panels.NewRelationManager(func(p *models.Product) *[]models.Tag { return &p.Tags }).
		RecordTitleAttribute(func(t *models.Tag) *string { return &t.Name }).
		Form(func(t *models.Tag) *form.Form {
			return form.New(form.NewTextInput(&t.Name).Required())
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(table.NewTextColumn(&t.Name))
		}).
		HeaderActions(action.NewCreateAction().CreateFunc(createTag), action.NewAttachAction()).
		RecordActions(action.NewEditAction().SaveFunc(renameTag), action.NewDetachAction())
}

func createTag(ctx context.Context, tag *models.Tag) (*models.Tag, error) {
	tag.Slug = str.Slug(tag.Name)
	return tag, model.Create(ctx, tag)
}

func renameTag(ctx context.Context, tag *models.Tag, values db.Values) error {
	return model.Update(ctx, tag, values)
}

//#endregion resources/lifecycle-hooks/manager

//#region resources/lifecycle-hooks/transactions

func outsideTransaction(tags *halogen.Resource[models.Tag, models.User]) {
	tags.WithoutDatabaseTransactions()
}

//#endregion resources/lifecycle-hooks/transactions
