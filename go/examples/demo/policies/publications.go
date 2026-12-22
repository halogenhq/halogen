package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// CreatePublication lets the admins launch a new title, from the page that
// registers one.
var CreatePublication = ability.New("PublicationPolicy", "create", publishes)

// UpdatePublication lets the admins edit the current title's profile.
var UpdatePublication = ability.New("PublicationPolicy", "update", publishes)

func publishes(ctx context.Context, user *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The publisher's admins look after its titles."))
}
