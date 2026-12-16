package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Profile is what the profile edits of the logged-in member of the team.
type Profile struct {
	Name  string `json:"name"`
	Email string `json:"email"`
}

// ProfilePage is the logged-in member's own page, first in the user menu,
// which reads their name in its mount and writes it in its submit, below
// which the panel offers to change the password. The address that they log
// in with, where their password reset links go, shows read-only. AI access
// lists the tokens and the clients that act as them.
func ProfilePage() *halogen.Page[Profile, models.User] {
	return halogen.NewPage[Profile]("Profile", policies.ViewPanel).
		//#region integrations/access/4
		Form(func(p *Profile) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Email).Email().Disabled(),
				form.NewAIAccess(),
			)
		}).
		//#endregion integrations/access/4
		MountFunc(func(_ context.Context, user *models.User) (*Profile, error) {
			return &Profile{Name: user.Name, Email: user.Email}, nil
		}).
		SubmitFunc(func(ctx context.Context, user *models.User, profile Profile) (*halogen.Notification, error) {
			if err := model.Update(ctx, user, db.Values{"name": profile.Name}); err != nil {
				return nil, err
			}

			return halogen.NewNotification("Profile saved.").Status(schema.StatusSuccess), nil
		})
}
