package policies

import (
	"context"

	"go.laravel.com/auth"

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

	return auth.Deny(models.Records.Message(ctx, "refusals.portal_for_writers"))
})
