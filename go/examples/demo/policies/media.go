package policies

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"demo/models"
	"demo/stores"
)

// MediaPolicy is the Media library's policy, where the editors keep the
// images of the articles: they rename an image for what it shows and delete
// the ones that no article shows any more, and the board browses them.
// Writers attach images to their own articles and moderators keep the
// comments, so neither opens the library.
type MediaPolicy struct{}

// Media is the Media library's policy.
var Media MediaPolicy

// Policy returns the policy as the library's resource takes it.
func (m MediaPolicy) Policy() halogen.Policy[stores.MediaFile, models.User] {
	return halogen.Policy[stores.MediaFile, models.User]{ViewAny: m.ViewAny, Create: m.Create, Update: m.Update, Delete: m.Delete}
}

// ViewAny lets the editors and the board browse the library.
func (MediaPolicy) ViewAny() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() || user.Role == models.RoleViewer {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.editors_keep_images"))
	}
}

// Create refuses everyone, since images arrive through the rich editor of
// the article that shows them.
func (MediaPolicy) Create() auth.Ability[models.User] {
	return func(ctx context.Context, _ *models.User) error {
		return auth.Deny(models.Records.Message(ctx, "refusals.attach_from_editor"))
	}
}

// Update lets the editors rename an image.
func (MediaPolicy) Update(*stores.MediaFile) auth.Ability[models.User] {
	return keepsImages
}

// Delete lets the editors delete an image that no article shows, so
// that no article loses a picture.
func (MediaPolicy) Delete(file *stores.MediaFile) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if err := keepsImages(ctx, user); err != nil {
			return err
		}
		shown, err := file.IsShown(ctx)
		if err != nil {
			return err
		}
		if shown {
			return auth.Deny(models.Records.Message(ctx, "refusals.image_in_use"))
		}

		return nil
	}
}

func keepsImages(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.editors_keep_images"))
}
