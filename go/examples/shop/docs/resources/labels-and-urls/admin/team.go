// Package admin holds the samples of the Go edition's page "Set labels,
// URLs and navigation" (docs/go/resources/labels-and-urls.md).
package admin

//#region resources/labels-and-urls/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Team is the shop's team at /admin/team, each a team member titled by
// their name, whom only an admin manages.
func Team() *halogen.Resource[models.User, models.User] {
	return panels.NewResource[models.User]().
		Slug("team").
		ModelLabel("team member").
		PluralModelLabel("team").
		NavigationLabel("Team").
		NavigationIcon(schema.IconUserCog).
		RecordTitleAttribute(func(u *models.User) *string { return &u.Name }).
		Policy(halogen.Policy[models.User, models.User]{
			ViewAny: managesTeam,
			Create:  managesTeam,
			Update:  func(*models.User) auth.Ability[models.User] { return managesTeam() },
			Delete:  removeMember,
		}).
		Form(func(u *models.User) *form.Form {
			return form.New(form.NewTextInput(&u.Name).Required().MaxLength(255))
		}).
		Table(func(u *models.User) *table.Table {
			return table.New(table.NewTextColumn(&u.Name).Sortable().Searchable())
		})
}

func managesTeam() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// An admin removes anyone from the team but themselves.
func removeMember(member *models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin && user.ID != member.ID)
	}
}

//#endregion resources/labels-and-urls/1
