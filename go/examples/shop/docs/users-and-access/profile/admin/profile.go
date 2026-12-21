package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// Profile holds the name that a team member edits.
type Profile struct {
	Name string `json:"name"`
}

// ProfilePage shows the team member's name, beside the section that deletes
// their account.
func ProfilePage() *halogen.Page[Profile, models.User] {
	return halogen.NewPage[Profile]("Profile", policies.ViewPanel).
		Form(func(p *Profile) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		MountFunc(func(_ context.Context, user *models.User) (*Profile, error) {
			return &Profile{Name: user.Name}, nil
		})
}
