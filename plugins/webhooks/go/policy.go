package webhooks

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
)

// User is what the plugin asks of the application's user. A delivery and a
// received call show the data that they carry, so answer for staff who may
// read it.
type User interface {
	auth.Authenticatable
	// CanViewWebhooks reports whether the user sees the webhooks, what was
	// sent to them and what was received.
	CanViewWebhooks() bool
	// CanManageWebhooks reports whether the user adds, changes and deletes
	// webhooks, reads their secrets, sends again and processes again.
	CanManageWebhooks() bool
}

// View lets the users who see the webhooks open their pages.
func View[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanViewWebhooks() {
			return auth.Deny(lang.Get(ctx, "You can't see the webhooks."))
		}

		return nil
	}
}

// Manage lets the users who change the webhooks change them.
func Manage[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanManageWebhooks() {
			return auth.Deny(lang.Get(ctx, "You can't change the webhooks."))
		}

		return nil
	}
}

// The Rust crate's policy types, which name the abilities in Rust and Go.
const (
	webhookPolicy     = "WebhookPolicy"
	webhookCallPolicy = "WebhookCallPolicy"
)

func policy[U User]() halogen.Policy[Endpoint, U] {
	return halogen.Policy[Endpoint, U]{
		Owner:   webhookPolicy,
		ViewAny: View[U],
		Create:  Manage[U],
		View:    func(*Endpoint) auth.Ability[U] { return View[U]() },
		Update:  func(*Endpoint) auth.Ability[U] { return Manage[U]() },
		Delete:  func(*Endpoint) auth.Ability[U] { return Manage[U]() },
	}
}

// Nobody writes a delivery or a received call.
func callPolicy[R any, U User](viewAny ability.Ability[U]) halogen.Policy[R, U] {
	return halogen.Policy[R, U]{
		Owner:   webhookCallPolicy,
		ViewAny: viewAny,
		Create:  nobody[U],
		View:    func(*R) auth.Ability[U] { return viewAny() },
		Update:  func(*R) auth.Ability[U] { return nobody[U]() },
		Delete:  func(*R) auth.Ability[U] { return nobody[U]() },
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

// CanViewWebhooks lets the check's user see the webhooks.
func (CheckUser) CanViewWebhooks() bool { return true }

// CanManageWebhooks lets the check's user change the webhooks.
func (CheckUser) CanManageWebhooks() bool { return true }
