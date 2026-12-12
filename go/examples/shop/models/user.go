// Package models holds Shop's models: its team, the catalog's categories,
// products and tags, and the customers and their orders.
package models

import (
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/mail"
)

// Role is what a member of the shop's team does, which the policies read.
type Role string

// The roles of the team.
const (
	// RoleAdmin keeps the catalog.
	RoleAdmin Role = "admin"
	// RoleStaff reads it.
	RoleStaff Role = "staff"
)

// User is a member of the shop's team.
type User struct {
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
	Timezone      *string   `json:"timezone"`
	RememberToken *string   `json:"-"`
	CreatedAt     time.Time `json:"created_at"`
	UpdatedAt     time.Time `json:"updated_at"`
}

var _ auth.Authenticatable = User{}

func (u User) AuthIdentifier() string {
	return strconv.FormatInt(u.ID, 10)
}

func (u User) AuthPassword() string {
	return u.Password
}

func (u User) AuthRememberToken() string {
	if u.RememberToken == nil {
		return ""
	}

	return *u.RememberToken
}

// MailAddress is where the panel mails the member, such as a password reset
// link.
func (u User) MailAddress() mail.Address {
	return mail.Address{Name: u.Name, Email: u.Email}
}
