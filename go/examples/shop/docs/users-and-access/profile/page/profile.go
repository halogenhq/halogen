// Package admin holds the samples for docs/users/profile.md.
package admin

//#region users-and-access/profile/profile-page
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

// Profile holds the name that a team member edits.
type Profile struct {
	Name string `json:"name"`
}

// ProfilePage lets a team member edit their own name.
func ProfilePage() *halogen.Page[Profile, models.User] {
	return halogen.NewPage[Profile]("Profile", policies.ViewPanel).
		Form(func(p *Profile) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		MountFunc(func(_ context.Context, user *models.User) (*Profile, error) {
			return &Profile{Name: user.Name}, nil
		}).
		SubmitFunc(saveProfile)
}

func saveProfile(ctx context.Context, user *models.User, profile Profile) (*halogen.Notification, error) {
	if err := model.Update(ctx, user, db.Values{"name": profile.Name}); err != nil {
		return nil, err
	}

	return halogen.NewNotification("Profile saved.").Status(schema.StatusSuccess), nil
}

//#endregion users-and-access/profile/profile-page
