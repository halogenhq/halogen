package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewPortal lets the magazine's writers, staff and freelance, into the
// contributors' portal at /write: the editors, the community team and the
// board work in /admin.
var ViewPortal = ability.New("PortalPolicy", "view_portal", func(ctx context.Context, user *models.User) error {
	if user.Role.IsWriter() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The portal is for the magazine's writers."))
})

// DeleteOwnPortalAccount lets a freelance writer leave the magazine from
// their portal profile, and their posts pass to an editor. A staff
// writer's account closes with their contract, from the Staff list.
var DeleteOwnPortalAccount = ability.New("PortalPolicy", "delete_own_account", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleContributor {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "An admin closes a staff account from the Staff list."))
})
