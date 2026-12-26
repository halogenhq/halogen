// Package models holds a sample for docs/users/company-login.md.
package models

import (
	"cmp"
	"context"
	"database/sql"
	"errors"
	"slices"
	"strings"

	"go.laravel.com/auth/social"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"

	"shop/models"
)

// Role is the shop's.
type Role = models.Role

// The roles that the groups give.
const (
	RoleAdmin = models.RoleAdmin
	RoleStaff = models.RoleStaff
)

// User is a member of the team, whose account at the company's provider is
// OktaID.
type User struct {
	model.Model

	ID       int64   `json:"id"`
	Name     string  `json:"name"`
	Email    string  `json:"email"`
	Password *string `json:"-"`
	Role     Role    `json:"role"`
	OktaID   *string `json:"-"`
}

var _ accounts.HasSocialLogin[User] = User{}

//#region users-and-access/company-login/groups

// roleOf returns the role that the user's groups give, or none.
func roleOf(profile *social.Profile) Role {
	groups, _ := profile.Raw["groups"].([]any)
	switch {
	case slices.Contains(groups, any("shop-admins")):
		return RoleAdmin
	case slices.Contains(groups, any("shop-staff")):
		return RoleStaff
	default:
		return ""
	}
}

// FindForSocialLogin finds the member who has the account, or adds them.
func (User) FindForSocialLogin(ctx context.Context, profile *social.Profile) (*User, error) {
	role := roleOf(profile)
	if role == "" {
		return nil, nil
	}
	user, err := model.Query[User]().WhereEq("okta_id", profile.ID).First(ctx)
	if errors.Is(err, sql.ErrNoRows) {
		email := strings.ToLower(profile.VerifiedEmail())
		if email == "" {
			return nil, nil
		}
		user, err = model.Query[User]().WhereEq("email", email).WhereNull("okta_id").First(ctx)
		if errors.Is(err, sql.ErrNoRows) {
			user = User{Name: cmp.Or(profile.Name, email), Email: email, OktaID: &profile.ID, Role: role}

			return &user, model.Create(ctx, &user)
		}
	}
	if err != nil {
		return nil, err
	}

	return &user, model.Update(ctx, &user, db.Values{"okta_id": profile.ID, "role": role})
}

//#endregion users-and-access/company-login/groups
