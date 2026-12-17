package health

import (
	"context"

	"go.laravel.com/auth"
)

// User is what the plugin asks of the application's user.
type User interface {
	auth.Authenticatable
	// CanViewHealth reports whether the user sees the checks' results, which
	// name the application's services and may quote their errors.
	CanViewHealth() bool
	// CanRunHealthChecks reports whether the user runs the checks, which sends
	// their notifications as a scheduled run does.
	CanRunHealthChecks() bool
}

// View lets the users who see the checks' results open the Health page.
func View[U User]() auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		if !(*user).CanViewHealth() {
			return auth.Deny("You can't see the application's health.")
		}

		return nil
	}
}

// Run lets the users who run the checks run them.
func Run[U User]() auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		if !(*user).CanRunHealthChecks() {
			return auth.Deny("You can't run the health checks.")
		}

		return nil
	}
}

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's key.
func (CheckUser) AuthIdentifier() string { return "1" }

// AuthPassword returns no password: the check signs in without one.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }

// CanViewHealth lets the check's user see the results.
func (CheckUser) CanViewHealth() bool { return true }

// CanRunHealthChecks lets the check's user run the checks.
func (CheckUser) CanRunHealthChecks() bool { return true }
