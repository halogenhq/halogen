package documents

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
)

// User is what the plugin asks of the application's user for its Documents
// page. The page lists every kept document of the tenant, whatever its record,
// so answer for the office's staff. A record's own actions follow the
// document's Authorize.
type User interface {
	auth.Authenticatable
	// CanViewDocuments reports whether the user sees the Documents page and
	// opens what it lists.
	CanViewDocuments() bool
	// CanManageDocuments reports whether the user emails a kept document from
	// the page, and deletes one.
	CanManageDocuments() bool
}

// View lets the users who see the kept documents open their page.
func View[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanViewDocuments() {
			return auth.Deny(lang.Get(ctx, "You can't see the documents."))
		}

		return nil
	}
}

// Manage lets the users who change the kept documents email and delete them.
func Manage[U User]() auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !(*user).CanManageDocuments() {
			return auth.Deny(lang.Get(ctx, "You can't change the documents."))
		}

		return nil
	}
}

const owner = "DocumentsPolicy"

// A record's action makes a document, never the page, and a kept one stays as
// it was made.
func policy[U User](viewAny ability.Ability[U]) halogen.Policy[DocumentRow, U] {
	return halogen.Policy[DocumentRow, U]{
		Owner:   owner,
		ViewAny: viewAny,
		Create:  nobody[U],
		View:    func(*DocumentRow) auth.Ability[U] { return viewAny() },
		Update:  func(*DocumentRow) auth.Ability[U] { return nobody[U]() },
		Delete:  func(*DocumentRow) auth.Ability[U] { return Manage[U]() },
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

// CanViewDocuments lets the check's user see the documents.
func (CheckUser) CanViewDocuments() bool { return true }

// CanManageDocuments lets the check's user change the documents.
func (CheckUser) CanManageDocuments() bool { return true }
