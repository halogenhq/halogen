package backup

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
)

// User is what the plugin asks of the application's user. A backup holds the
// data of every tenant, so answer for the application's own staff, never for a
// tenant's administrators.
type User interface {
	auth.Authenticatable
	// CanViewBackups reports whether the user sees the backups, their health
	// and why a run failed.
	CanViewBackups() bool
	// CanManageBackups reports whether the user makes a backup and deletes an
	// archive.
	CanManageBackups() bool
	// CanDownloadBackups reports whether the user downloads an archive, which
	// is the whole database and the application's files.
	CanDownloadBackups() bool
}

// View lets the users who see the backups open their page.
func View[U User]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanViewBackups() }, textCantView)
}

// Manage lets the users who change the backups make one and delete an
// archive.
func Manage[U User]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanManageBackups() }, textCantManage)
}

// Download lets the users who may have the whole database download an
// archive.
func Download[U User]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanDownloadBackups() }, textCantDownload)
}

func nobody[U User]() auth.Ability[U] {
	return func(context.Context, *U) error { return auth.Allow(false) }
}

func ability[U User](allowed func(user U) bool, denial text) auth.Ability[U] {
	return func(ctx context.Context, user *U) error {
		if !allowed(*user) {
			return auth.Deny(Catalog.Message(ctx, denial))
		}

		return nil
	}
}

// A run makes an archive, never a form, nobody edits one, and the newest of a
// destination stays. The abilities go by the Rust edition's policy type, so a
// role's grant of BackupPolicy::delete holds in both editions.
func policy[U User]() halogen.Policy[Archive, U] {
	return halogen.Policy[Archive, U]{
		Owner:   "BackupPolicy",
		ViewAny: View[U],
		Create:  nobody[U],
		View:    func(*Archive) auth.Ability[U] { return View[U]() },
		Update:  func(*Archive) auth.Ability[U] { return nobody[U]() },
		Delete: func(archive *Archive) auth.Ability[U] {
			if archive.IsNewest {
				return func(ctx context.Context, _ *U) error { return auth.Deny(Catalog.Message(ctx, textNewest)) }
			}

			return Manage[U]()
		},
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

// CanViewBackups lets the check's user see the backups.
func (CheckUser) CanViewBackups() bool { return true }

// CanManageBackups lets the check's user make a backup and delete an archive.
func (CheckUser) CanManageBackups() bool { return true }

// CanDownloadBackups lets the check's user download an archive.
func (CheckUser) CanDownloadBackups() bool { return true }
