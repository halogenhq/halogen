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

// ViewAnalytics lets the admins and editors open the website's analytics
// from the sidebar.
func ViewAnalytics() auth.Ability[models.User] {
	return editors("Only editors read the analytics.")
}

// ViewStyleGuide lets the staff who write and edit open the style guide
// from the user menu.
func ViewStyleGuide() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleEditor || user.Role.IsWriter() {
			return nil
		}

		return auth.Deny("The style guide is the writers'.")
	}
}

// ViewSettings lets the editors, and the viewers and authors who read them,
// open the publication's settings.
func ViewSettings() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role.CanEdit() || user.Role == models.RoleViewer || user.Role == models.RoleAuthor {
			return nil
		}

		return auth.Deny("The editors keep the publication's settings.")
	}
}

// UpdateSettings lets only the editors save the publication's settings.
func UpdateSettings() auth.Ability[models.User] {
	return editors("Only editors change the settings.")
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
