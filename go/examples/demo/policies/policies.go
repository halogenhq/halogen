// Package policies says what each role of the magazine's staff may do in the
// admin panel, as The Forge's Rust edition's policies do: by the staff
// member's Role, never by who they are.
package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ViewPanel lets every staff member into the admin panel.
func ViewPanel() auth.Ability[models.User] {
	return allow
}

// allow lets in every staff member whom the panel lets in.
func allow(context.Context, *models.User) error {
	return nil
}

// editors allows admins and editors, and denies the rest with message.
func editors(message string) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role.CanEdit() {
			return nil
		}

		return auth.Deny(message)
	}
}
