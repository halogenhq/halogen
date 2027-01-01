package emailtexts

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
)

// User is what the plugin asks of the application's user. Under a tenant,
// answer for the tenant that the request is in.
//
// A user who has CanSendTestEmails() bool too answers with it who sends a test
// of an email, to any address. Without it, those who change the texts do. A
// user who has TestEmailAddress() string is offered that address.
type User interface {
	auth.Authenticatable
	// CanViewEmailTexts reports whether the user reads the emails' texts, with
	// a preview of each.
	CanViewEmailTexts() bool
	// CanManageEmailTexts reports whether the user changes a text and resets it
	// to the default. One who doesn't read the texts changes none.
	CanManageEmailTexts() bool
}

// View lets the users who read the texts open their pages.
func View[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanViewEmailTexts() {
			return auth.Deny(lang.Get(ctx, "You can't see the emails' texts."))
		}

		return nil
	}
}

// Manage lets the users who change the texts change one or reset it.
func Manage[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if err := View[U]()(ctx, user); err != nil {
			return err
		}
		if !(*user).CanManageEmailTexts() {
			return auth.Deny(lang.Get(ctx, "You can't change the emails' texts."))
		}

		return nil
	}
}

// Test lets the users who send a test send one.
func Test[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if err := View[U]()(ctx, user); err != nil {
			return err
		}
		can := (*user).CanManageEmailTexts()
		if tester, ok := any(user).(interface{ CanSendTestEmails() bool }); ok {
			can = tester.CanSendTestEmails()
		}
		if !can {
			return auth.Deny(lang.Get(ctx, "You can't send a test email."))
		}

		return nil
	}
}

func testAddress[U User](user *U) string {
	if addressed, ok := any(user).(interface{ TestEmailAddress() string }); ok {
		return addressed.TestEmailAddress()
	}

	return ""
}

// The Rust crate's policy type, which names the abilities in Rust and Go.
const owner = "EmailTextsPolicy"

// The panel's languages come from the application's code, and a text is reset
// to the default, never deleted.
func (p *Plugin[U]) policy() halogen.Policy[LanguageText, U] {
	nobody := func() auth.Ability[U] {
		return func(context.Context, *U) error { return auth.Allow(false) }
	}

	return halogen.Policy[LanguageText, U]{
		Owner:   owner,
		ViewAny: p.viewAny,
		Create:  nobody,
		View:    func(*LanguageText) auth.Ability[U] { return p.viewAny() },
		Update:  func(*LanguageText) auth.Ability[U] { return Manage[U]() },
		Delete:  func(*LanguageText) auth.Ability[U] { return nobody() },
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

// CanViewEmailTexts lets the check's user see the texts.
func (CheckUser) CanViewEmailTexts() bool { return true }

// CanManageEmailTexts lets the check's user change the texts.
func (CheckUser) CanManageEmailTexts() bool { return true }
