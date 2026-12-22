package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

//#region integrations/access/4

// ProfileForm lets a member of the team manage their own tokens and clients.
func ProfileForm(p *admin.Profile) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewAIAccess(),
	)
}

//#endregion integrations/access/4

// ProfilePanel is the panel with the form on its profile page.
func ProfilePanel() *halogen.Panel[models.User] {
	return admin.ForProducts(Panel()).Profile(halogen.NewPage[admin.Profile]("Profile", policies.ViewPanel).
		Form(ProfileForm).
		MountFunc(func(_ context.Context, user *models.User) (*admin.Profile, error) {
			return &admin.Profile{Name: user.Name}, nil
		}).
		SubmitFunc(func(context.Context, *models.User, admin.Profile) (*halogen.Notification, error) {
			return halogen.NewNotification("Profile saved.").Status(schema.StatusSuccess), nil
		}))
}
