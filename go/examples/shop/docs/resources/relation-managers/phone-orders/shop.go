package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

var panels = halogen.For[models.User]()

// Teammates lists the team, each with their phone orders.
func Teammates() *halogen.Resource[Teammate, models.User] {
	allow := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return nil }
	}

	return panels.NewResource[Teammate]().
		Policy(halogen.Policy[Teammate, models.User]{
			ViewAny: allow,
			Create:  allow,
			Update:  func(*Teammate) auth.Ability[models.User] { return allow() },
			Delete:  func(*Teammate) auth.Ability[models.User] { return allow() },
		}).
		RecordTitleAttribute(func(t *Teammate) *string { return &t.Name }).
		Form(func(t *Teammate) *form.Form { return form.New(form.NewTextInput(&t.Name).Required()) }).
		Table(func(t *Teammate) *table.Table { return table.New(table.NewTextColumn(&t.Name)) }).
		RelationManagers(PhoneOrdersManager())
}
