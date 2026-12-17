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
	// CanManageBackups reports whether the user makes a backup and deletes one.
	CanManageBackups() bool
	// CanDownloadBackups reports whether the user downloads a backup, which is
	// the whole database and the application's files.
	CanDownloadBackups() bool
}

// View lets the users who see the backups open their page.
func View[U User]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanViewBackups() }, "You can't see the application's backups.")
}

// Manage lets the users who change the backups make and delete one.
func Manage[U User]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanManageBackups() }, "You can't change the application's backups.")
}

// Download lets the users who may have the whole database download a backup.
func Download[U User]() auth.Ability[U] {
	return ability(func(user U) bool { return user.CanDownloadBackups() }, "You can't download the application's backups.")
}

func ability[U User](allowed func(user U) bool, denial string) auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		if !allowed(*user) {
			return auth.Deny(denial)
		}

		return nil
	}
}

// A run makes a backup, never a form, and the last one of a destination stays.
func policy[U User]() halogen.Policy[Backup, U] {
	return halogen.Policy[Backup, U]{
		ViewAny: View[U],
		View:    func(*Backup) auth.Ability[U] { return View[U]() },
		Delete: func(backup *Backup) auth.Ability[U] {
			if backup.IsNewest {
				return func(context.Context, *U) error { return auth.Deny(lastOne) }
			}

			return Manage[U]()
		},
	}
}

const lastOne = "It is the last backup of its destination."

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

// CanManageBackups lets the check's user make and delete one.
func (CheckUser) CanManageBackups() bool { return true }

// CanDownloadBackups lets the check's user download one.
func (CheckUser) CanDownloadBackups() bool { return true }
