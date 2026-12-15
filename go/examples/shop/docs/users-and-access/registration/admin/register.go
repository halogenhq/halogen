// Package admin holds the sign-up page of the Go edition's page "Let users
// sign up" (docs/go/users-and-access/registration.md).
package admin

//#region users-and-access/registration/2
import (
	"context"
	"strings"

	"go.laravel.com/hash"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// teamDomain is the address every member of the team has.
const teamDomain = "@example.com"

// SignUp is what a new colleague enters on the sign-up page, beside the
// password and its confirmation, which the panel adds and checks.
type SignUp struct {
	Name  string `json:"name"`
	Email string `json:"email"`
}

// RegisterPage returns the sign-up page, where a new colleague creates their
// account with their work address.
func RegisterPage() *accounts.Registration[models.User] {
	return accounts.NewRegistration(registerForm, registerAccount)
}

func registerForm(p *SignUp) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255).Autocomplete(schema.AutocompleteName),
		// One address opens one account, whatever its case.
		form.NewTextInput(&p.Email).Email().Required().MaxLength(255).Autocomplete(schema.AutocompleteUsername).
			DehydrateStateFunc(func(state any) any {
				if email, ok := state.(string); ok {
					return strings.ToLower(email)
				}
				return state
			}).
			UniqueIn(func(u *models.User) *string { return &u.Email }),
	)
}

func registerAccount(ctx context.Context, data SignUp, password string) (*models.User, error) {
	if !strings.HasSuffix(data.Email, teamDomain) {
		return nil, &web.InputError{Fields: validation.Errors{
			{Field: "email", Messages: []string{"Sign up with your work address."}},
		}}
	}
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

//#endregion users-and-access/registration/2
