// Package admin holds the sign-up page that asks for the team's rules, of
// the Go edition's page "Let users sign up"
// (docs/go/users-and-access/registration.md).
package admin

//#region users-and-access/registration/4
import (
	"context"

	"go.laravel.com/hash"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// SignUp is what the sign-up asks for beyond the password.
type SignUp struct {
	Name         string `json:"name"`
	Email        string `json:"email"`
	AcceptsRules bool   `json:"accepts_rules"`
}

// RegisterPage returns the sign-up page, which takes a work address and the
// team's rules.
func RegisterPage() *accounts.Registration[models.User] {
	return accounts.NewRegistration(registerForm, registerAccount)
}

func registerForm(p *SignUp) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewTextInput(&p.Email).Email().Required().MaxLength(255).
			HelperText("Your work address, which receives the link to verify it.").
			EndsWith("@example.com").
			UniqueIn(func(u *models.User) *string { return &u.Email }),
		form.NewCheckbox(&p.AcceptsRules).
			Label("I've read the team's rules for handling customers' data").
			Accepted(),
	)
}

func registerAccount(ctx context.Context, data SignUp, password string) (*models.User, error) {
	digest, err := hash.Make(ctx, password)
	if err != nil {
		return nil, err
	}
	user := &models.User{Name: data.Name, Email: data.Email, Password: digest, Role: models.RoleStaff}
	if err := model.Create(ctx, user); err != nil {
		return nil, err
	}

	return user, nil
}

//#endregion users-and-access/registration/4
