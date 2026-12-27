package medialibrary

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
)

// MediaUser is what the plugin asks of the application's user for its Media
// page, and for the files that a field with ExistingMedia offers. Both list
// the media of every record and every tenant, so answer for the
// application's own staff, never for a tenant's administrators. Everything
// else of a record's media field follows the record's own policy.
type MediaUser interface {
	auth.Authenticatable
	// CanViewMedia reports whether the user sees the Media page, downloads
	// an original from it, and chooses among its files in a field with
	// ExistingMedia.
	CanViewMedia() bool
	// CanManageMedia reports whether the user renames media, regenerates
	// their conversions and deletes them on the Media page.
	CanManageMedia() bool
}

// View lets the users who see the media library open the Media page and
// download an original.
func View[U MediaUser]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanViewMedia() }, "You can't see the media library.")
}

// Manage lets the users who change the media library rename, regenerate and
// delete a media.
func Manage[U MediaUser]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanManageMedia() }, "You can't change the media library.")
}

func ability[U MediaUser](allowed func(user U) bool, denial string) auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !allowed(*user) {
			return auth.Deny(lang.Get(ctx, denial))
		}

		return nil
	}
}

func nobody[U MediaUser]() auth.Ability[U] {
	return func(context.Context, *U) error { return auth.Allow(false) }
}

const policyOwner = "MediaPolicy"

// A record's form adds media, never the Media page, which renames through
// its action and has no form. The abilities go by the Rust crate's policy
// type, so a role's grant of MediaPolicy::delete holds in Rust and Go.
func policy[U MediaUser]() halogen.Policy[MediaFile, U] {
	return halogen.Policy[MediaFile, U]{
		Owner:   policyOwner,
		ViewAny: View[U],
		Create:  nobody[U],
		View:    func(*MediaFile) auth.Ability[U] { return View[U]() },
		Update:  func(*MediaFile) auth.Ability[U] { return nobody[U]() },
		Delete:  func(*MediaFile) auth.Ability[U] { return Manage[U]() },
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

// CanViewMedia lets the check's user see the Media page.
func (CheckUser) CanViewMedia() bool { return true }

// CanManageMedia lets the check's user change the media.
func (CheckUser) CanManageMedia() bool { return true }
