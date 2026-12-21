package admin

//#region users-and-access/profile/2
//#region users-and-access/profile/email-change-3
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Profile holds the changes a team member submits.
type Profile struct {
	Name            string  `json:"name"`
	Email           string  `json:"email"`
	CurrentPassword *string `json:"current_password"`
}

// ProfilePage lets a team member edit their name and request an email change.
func ProfilePage() *halogen.Page[Profile, models.User] {
	return halogen.NewPage[Profile]("Profile", policies.ViewPanel).
		Form(func(p *Profile) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Email).Email().Required().MaxLength(255),
				form.NewTextInput(&p.CurrentPassword).Password().CurrentPassword().
					Hint("Required to change your email address."),
			)
		}).
		MountFunc(func(_ context.Context, user *models.User) (*Profile, error) {
			return &Profile{Name: user.Name, Email: user.Email}, nil
		}).
		SubmitFunc(saveProfile)
}

func saveProfile(ctx context.Context, user *models.User, profile Profile) (*halogen.Notification, error) {
	if profile.Email != user.Email {
		if profile.CurrentPassword == nil || *profile.CurrentPassword == "" {
			return nil, &web.InputError{Fields: validation.Errors{
				{Field: "current_password", Messages: []string{"Enter your current password."}},
			}}
		}
		taken, err := model.Query[models.User]().WhereEq("email", profile.Email).Exists(ctx)
		if err != nil {
			return nil, err
		}
		if taken {
			return nil, &web.InputError{Fields: validation.Errors{
				{Field: "email", Messages: []string{"This address is already in use."}},
			}}
		}
		if err := accounts.RequestEmailChange(ctx, user, profile.Email); err != nil {
			return nil, err
		}
	}
	if err := model.Update(ctx, user, db.Values{"name": profile.Name}); err != nil {
		return nil, err
	}
	return halogen.NewNotification("Profile saved.").Status(schema.StatusSuccess), nil
}

//#endregion users-and-access/profile/email-change-3
//#endregion users-and-access/profile/2
