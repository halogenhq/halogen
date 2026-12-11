// Package models holds Shop's models: its team, its customers, and the
// catalog's categories, products and tags.
package models

import (
	"strconv"
	"time"

	"go.laravel.com/auth"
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
	RememberToken   *string    `json:"-"`
	CreatedAt       time.Time  `json:"created_at"`
	UpdatedAt       time.Time  `json:"updated_at"`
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
