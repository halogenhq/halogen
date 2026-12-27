package featureflags

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
)

// User is what the plugin asks of the application's user. The flags serve
// every tenant of the application, so answer for its own staff, never for a
// tenant's administrators.
type User interface {
	auth.Authenticatable
	// CanViewFeatureFlags reports whether the user sees the flags and whom
	// each is on for.
	CanViewFeatureFlags() bool
	// CanManageFeatureFlags reports whether the user turns a flag on and off
	// and forgets its values. One who doesn't see the flags changes none.
	CanManageFeatureFlags() bool
}

// View lets the users who see the flags open their pages.
func View[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanViewFeatureFlags() {
			return auth.Deny(lang.Get(ctx, "You can't see the application's feature flags."))
		}

		return nil
	}
}

// Manage lets the users who change the flags change them.
func Manage[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if err := View[U]()(ctx, user); err != nil {
			return err
		}
		if !(*user).CanManageFeatureFlags() {
			return auth.Deny(lang.Get(ctx, "You can't change the application's feature flags."))
		}

		return nil
	}
}

// The Rust crate's policy type, which names the abilities in Rust and Go.
const owner = "FeatureFlagsPolicy"

// A flag comes from the application's code, and a value from a check of it.
func policy[R any, U User](viewAny ability.Ability[U]) halogen.Policy[R, U] {
	nobody := func() auth.Ability[U] {
		return func(context.Context, *U) error { return auth.Allow(false) }
	}

	return halogen.Policy[R, U]{
		Owner:   owner,
		ViewAny: viewAny,
		Create:  nobody,
		View:    func(*R) auth.Ability[U] { return viewAny() },
		Update:  func(*R) auth.Ability[U] { return nobody() },
		Delete:  func(*R) auth.Ability[U] { return nobody() },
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

// CanViewFeatureFlags lets the check's user see the flags.
func (CheckUser) CanViewFeatureFlags() bool { return true }

// CanManageFeatureFlags lets the check's user change the flags.
func (CheckUser) CanManageFeatureFlags() bool { return true }
