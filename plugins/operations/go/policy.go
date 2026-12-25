package operations

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
)

// User is what the plugin asks of the application's user. The queue and the
// workflows serve every tenant of the application, so answer for its own
// staff, never for a tenant's administrators.
type User interface {
	auth.Authenticatable
	// CanViewOperations reports whether the user sees the queued work, whose
	// errors may quote what a job worked on.
	CanViewOperations() bool
	// CanManageOperations reports whether the user forgets and retries a
	// failed job, and cancels and retries a batch or a workflow's run. A retry
	// does its work again.
	CanManageOperations() bool
}

// View lets the users who see the queued work open its pages.
func View[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanViewOperations() {
			return auth.Deny(lang.Get(ctx, "You can't see the application's queued work."))
		}

		return nil
	}
}

// Manage lets the users who change the queued work change it.
func Manage[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanManageOperations() {
			return auth.Deny(lang.Get(ctx, "You can't change the application's queued work."))
		}

		return nil
	}
}

// The Rust crate's policy type, which names the abilities in Rust and Go:
// one policy for the three resources, which a role grants once.
const owner = "OperationsPolicy"

// Only the application adds to its queued work, and nobody edits it.
func policy[R any, U User](viewAny ability.Ability[U]) halogen.Policy[R, U] {
	return halogen.Policy[R, U]{
		Owner:   owner,
		ViewAny: viewAny,
		Create:  nobody[U],
		View:    func(*R) auth.Ability[U] { return viewAny() },
		Update:  func(*R) auth.Ability[U] { return nobody[U]() },
		Delete:  func(*R) auth.Ability[U] { return Manage[U]() },
	}
}

func nobody[U User]() auth.Ability[U] {
	return func(context.Context, *U) error { return auth.Allow(false) }
}

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's key.
func (CheckUser) AuthIdentifier() string { return "1" }

// AuthPassword returns no password: the check signs in without one.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }

// CanViewOperations lets the check's user see the queued work.
func (CheckUser) CanViewOperations() bool { return true }

// CanManageOperations lets the check's user change the queued work.
func (CheckUser) CanManageOperations() bool { return true }
