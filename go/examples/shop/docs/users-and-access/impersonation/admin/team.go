// Package admin holds the samples for docs/users-and-access/impersonation.md.
package admin

//#region users-and-access/impersonation/2
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

func manageTeam() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

func keepMembership() auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		return auth.Deny("Manage membership outside the directory.")
	}
}

// Team lets admins find a colleague and open their panel.
func Team() *halogen.Resource[models.User, models.User] {
	return panels.NewResource[models.User]().
		Slug("team").WithoutCreatePage().
		RecordTitleAttribute(func(u *models.User) *string { return &u.Name }).
		Policy(halogen.Policy[models.User, models.User]{
			ViewAny: manageTeam,
			Create:  keepMembership,
			Update:  func(*models.User) auth.Ability[models.User] { return manageTeam() },
			Delete:  func(*models.User) auth.Ability[models.User] { return keepMembership() },
		}).
		Form(func(u *models.User) *form.Form {
			return form.New(form.NewTextInput(&u.Name).Required().MaxLength(255))
		}).
		Table(func(u *models.User) *table.Table {
			return table.New(
				table.NewTextColumn(&u.Name).Description(&u.Email).Searchable(),
				table.NewTextColumn(&u.Role).Badge(),
			)
		}).
		RecordActions(action.NewEditAction(), accounts.NewImpersonateAction())
}

// Panel enables impersonation from the team directory.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Impersonation().Resources(Team())
}

//#endregion users-and-access/impersonation/2

var panels = halogen.For[models.User]()
