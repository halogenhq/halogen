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
	return editors("refusals.editors_read_analytics")
}

// ViewStyleGuide lets the staff who write and edit open the style guide
// from the user menu.
func ViewStyleGuide() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role == models.RoleEditor || user.Role.IsWriter() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.style_guide_writers"))
	}
}

// ViewSettings lets the editors, and the viewers and authors who read them,
// open the publication's settings.
func ViewSettings() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() || user.Role == models.RoleViewer || user.Role == models.RoleAuthor {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.editors_keep_settings"))
	}
}

// UpdateSettings lets only the editors save the publication's settings.
func UpdateSettings() auth.Ability[models.User] {
	return editors("refusals.editors_change_settings")
}

func allow(context.Context, *models.User) error {
	return nil
}

// The refusal is a key of the Records catalog, read in the request's
// language.
func editors(refusal string) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, refusal))
	}
}

// ShareScreens lets the editors and the admins share a screen that they
// saved with the newsroom, and pin it to everyone's sidebar.
func ShareScreens() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanEdit())
	}
}
