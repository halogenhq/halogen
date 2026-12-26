package health

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"
)

// User is what the plugin asks of the application's user. The checks are the
// whole application's, whatever the panel's tenant, so its methods answer for
// the application's own staff, never for a tenant's admin.
type User interface {
	auth.Authenticatable
	// CanViewHealth reports whether the user sees the checks' results, which
	// name the application's services and may quote their errors.
	CanViewHealth() bool
	// CanRunHealthChecks reports whether the user runs the checks, which calls
	// every check and sends their notifications as a scheduled run does.
	CanRunHealthChecks() bool
}

// The users who see the checks' results open the Health page and see the
// summary, as HealthPolicy::view.
func viewsHealth[U User](ctx context.Context, user *U) error {
	if !(*user).CanViewHealth() {
		return auth.Deny(lang.Get(ctx, "You can't see the application's health."))
	}

	return nil
}

// The users who run the checks, as RunHealthChecks' Authorize asks.
func runsChecks[U User](ctx context.Context, user *U) error {
	if !(*user).CanRunHealthChecks() {
		return auth.Deny(lang.Get(ctx, "You can't run the health checks."))
	}

	return nil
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
