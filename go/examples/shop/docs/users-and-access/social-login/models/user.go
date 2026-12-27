// Package models holds a sample for docs/users/social-login.md.
package models

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
)

// User is a member of the team, who may have no password.
type User struct {
	model.Model

	ID              int64      `json:"id"`
	Email           string     `json:"email"`
	EmailVerifiedAt *time.Time `json:"email_verified_at"`
	Password        *string    `json:"-"`
}

var _ accounts.HasSocialLogin[User] = User{}

//#region users-and-access/social-login/3

// FindForSocialLogin finds the member whose address is the provider's
// verified address, or none.
func (User) FindForSocialLogin(ctx context.Context, profile *social.Profile) (*User, error) {
	email := profile.VerifiedEmail()
	if email == "" {
		return nil, nil
	}
	found, err := model.Query[User]().WhereEq("email", email).First(ctx)
	user, err := auth.Found(&found, err)
	if err != nil || user == nil || user.EmailVerifiedAt != nil {
		return user, err
	}

	return user, model.Update(ctx, user, db.Values{
		"password":          nil,
		"email_verified_at": date.Now(ctx),
	})
}

//#endregion users-and-access/social-login/3
