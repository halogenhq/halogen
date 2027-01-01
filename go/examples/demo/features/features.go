// Package features defines what the editor-in-chief opens to the staff by
// steps, on the Feature flags page.
package features

import (
	"context"

	"go.laravel.com/feature"

	"demo/models"
)

// SharedPreviews is who may make a link that shows a draft to anyone. The
// editors may, and the writers once the editor-in-chief trusts them with it.
var SharedPreviews = feature.Define("shared_previews", func(_ context.Context, user *models.User) (bool, error) {
	return user.Role.CanEdit(), nil
})

// All are The Forge's features.
var All = []feature.Definition{SharedPreviews}
