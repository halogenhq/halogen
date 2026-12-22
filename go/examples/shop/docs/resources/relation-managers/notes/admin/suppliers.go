// Package admin holds the suppliers' notes manager of the page "Relation
// managers" (docs/resources/managing-relationships.md), which associates a note
// with a supplier through its morph.
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/resources/relation-managers/notes/models"
)

//#region resources/relation-managers/supplier-notes

// NotesManager keeps the team's notes on a supplier.
func NotesManager() *halogen.RelationManager[models.Supplier, models.Note, models.User] {
	return panels.NewRelationManager(func(s *models.Supplier) *[]models.Note { return &s.Notes }).
		RecordTitleAttribute(func(n *models.Note) *string { return &n.Body }).
		Form(func(n *models.Note) *form.Form {
			return form.New(form.NewTextarea(&n.Body).Required().MaxLength(2000))
		}).
		Table(func(n *models.Note) *table.Table {
			return table.New(
				table.NewTextColumn(&n.Body).Limit(80).Searchable(),
				table.NewTextColumn(&n.CreatedAt).DateTime().Sortable(),
			)
		}).
		HeaderActions(action.NewCreateAction(), action.NewAssociateAction()).
		RecordActions(action.NewEditAction(), action.NewDissociateAction())
}

//#endregion resources/relation-managers/supplier-notes

// Suppliers lists the suppliers, with their notes on their pages.
func Suppliers() *halogen.Resource[models.Supplier, models.User] {
	return panels.NewResource[models.Supplier]().
		Policy(halogen.Policy[models.Supplier, models.User]{
			ViewAny: team, Create: team,
			Update: func(*models.Supplier) auth.Ability[models.User] { return team() },
			Delete: func(*models.Supplier) auth.Ability[models.User] { return team() },
		}).
		Form(func(s *models.Supplier) *form.Form { return form.New(form.NewTextInput(&s.Name).Required()) }).
		Table(func(s *models.Supplier) *table.Table { return table.New(table.NewTextColumn(&s.Name)) }).
		RelationManagers(NotesManager())
}

// Notes lists the team's notes, whose policy the manager keeps to.
func Notes() *halogen.Resource[models.Note, models.User] {
	return panels.NewResource[models.Note]().
		Policy(halogen.Policy[models.Note, models.User]{
			ViewAny: team, Create: team,
			Update: func(*models.Note) auth.Ability[models.User] { return team() },
			Delete: func(*models.Note) auth.Ability[models.User] { return team() },
		}).
		Form(func(n *models.Note) *form.Form { return form.New(form.NewTextarea(&n.Body).Required()) }).
		Table(func(n *models.Note) *table.Table { return table.New(table.NewTextColumn(&n.Body)) })
}

var panels = halogen.For[models.User]()

func team() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}
