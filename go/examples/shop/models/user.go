// Package models holds Shop's models: its team, the catalog's categories,
// products and tags, and the customers and their orders.
package models

import (
	"context"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
)

//#region getting-started/tutorial/set-up-4

// Role is what a member of the shop's team does, which the policies read.
type Role string

// The roles of the team.
const (
	// RoleAdmin keeps the catalog.
	RoleAdmin Role = "admin"
	// RoleStaff reads it.
	RoleStaff Role = "staff"
)

//#endregion getting-started/tutorial/set-up-4

//#region users-and-access/mfa/2

// User is a member of the shop's team.
type User struct {
	model.Model

	ID              int64      `json:"id"`
	Name            string     `json:"name"`
	Email           string     `json:"email"`
	EmailVerifiedAt *time.Time `json:"email_verified_at"`
	Password        string     `json:"-"`
	Role            Role       `json:"role"`
	// Locale is the language the panel speaks to them, a BCP 47 tag such as
	// es, or nil for the panel's.
	Locale *string `json:"locale"`
	// Timezone is the IANA time zone they work in, such as Europe/Madrid, or
	// nil for the panel's.
	Timezone      *string `json:"timezone"`
	RememberToken *string `json:"-"`
	// AppAuthenticationSecret is the secret of the member's authenticator
	// app, encrypted, while app authentication is on.
	AppAuthenticationSecret *crypt.Encrypted[string] `json:"-"`
	// AppAuthenticationLastStep is the last time step whose code passed, so
	// that a code passes once.
	AppAuthenticationLastStep *int64 `json:"-"`
	// AppAuthenticationRecoveryCodes are the hashes of the unused recovery
	// codes, encrypted.
	AppAuthenticationRecoveryCodes *crypt.Encrypted[[]string] `json:"-"`
	// HasEmailAuthentication is whether the panel mails the member a code as
	// they log in.
	HasEmailAuthentication bool `json:"has_email_authentication" db:",default"`
	// Passkeys are the passkeys that the member added on their profile.
	Passkeys *db.JSON[[]accounts.Passkey] `json:"-"`
	// KeyFobSerial is the number on the key fob that the member logs in with,
	// if they carry one.
	KeyFobSerial *string   `json:"-"`
	CreatedAt    time.Time `json:"created_at"`
	UpdatedAt    time.Time `json:"updated_at"`
}

//#endregion users-and-access/mfa/2

var _ auth.MustVerifyEmail = User{}

// AuthIdentifier returns the member's ID, which the session keeps.
func (u User) AuthIdentifier() string {
	return strconv.FormatInt(u.ID, 10)
}

// AuthPassword returns the hash that a login checks.
func (u User) AuthPassword() string {
	return u.Password
}

// AuthRememberToken returns the token of a remembered login, or none.
func (u User) AuthRememberToken() string {
	if u.RememberToken == nil {
		return ""
	}

	return *u.RememberToken
}

//#region users-and-access/registration/email-verification-2

// HasVerifiedEmail reports whether the member opened the link that
// verifies their address.
func (u User) HasVerifiedEmail() bool {
	return u.EmailVerifiedAt != nil
}

// EmailForVerification returns the address that the link goes to.
func (u User) EmailForVerification() string {
	return u.Email
}

//#endregion users-and-access/registration/email-verification-2

//#region users-and-access/password-reset/mail-address

// MailAddress is where the panel mails the member, such as a password reset
// or a verification link.
func (u User) MailAddress() mail.Address {
	return mail.Address{Name: u.Name, Email: u.Email}
}

//#endregion users-and-access/password-reset/mail-address

//#region users-and-access/social-login/3

// FindForSocialLogin finds the member whose address is the provider's
// verified address, or none.
func (User) FindForSocialLogin(ctx context.Context, profile *social.Profile) (*User, error) {
	email := profile.VerifiedEmail()
	if email == "" {
		return nil, nil
	}

	return auth.ModelUsers[User]{}.FindByEmail(ctx, email)
}

//#endregion users-and-access/social-login/3
