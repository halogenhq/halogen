// Package admin holds the samples for docs/users/impersonation.md.
package admin

//#region users-and-access/impersonation/2
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

var panels = halogen.For[models.User]()

func managesTeam() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

func nobody() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return auth.Allow(false) }
}

// Team is the list of the team, whose members join and leave elsewhere.
func Team() *halogen.Resource[models.User, models.User] {
	return panels.NewResource[models.User]().
		Slug("team").
		RecordTitleAttribute(func(u *models.User) *string { return &u.Name }).
		Policy(halogen.Policy[models.User, models.User]{
			Owner:   "TeamPolicy",
			ViewAny: managesTeam,
			Create:  nobody,
			Update:  func(*models.User) auth.Ability[models.User] { return managesTeam() },
			Delete:  func(*models.User) auth.Ability[models.User] { return nobody() },
		}).
		Form(func(u *models.User) *form.Form {
			return form.New(form.NewTextInput(&u.Name).Required().MaxLength(255))
		}).
		Table(func(u *models.User) *table.Table {
			return table.New(
				table.NewTextColumn(&u.Name).Searchable(),
				table.NewTextColumn(&u.Email),
			)
		}).
		RecordActions(action.NewEditAction(), accounts.NewImpersonateAction())
}

//#endregion users-and-access/impersonation/2
