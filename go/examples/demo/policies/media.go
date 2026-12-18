package policies

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"

	"demo/models"
	"demo/stores"
)

// Media is the Media library's policy, where the editors keep the images of
// the articles: they rename an image for what it shows and delete the ones
// that no article shows any more, and the board browses them. Writers attach
// images to their own articles and moderators keep the comments, so neither
// opens the library.
func Media() halogen.Policy[stores.MediaFile, models.User] {
	return halogen.Policy[stores.MediaFile, models.User]{
		Owner:   "MediaPolicy",
		ViewAny: ViewMedia,
		Create:  createMedia,
		Update:  UpdateMedia,
		Delete:  DeleteMedia,
	}
}

// ViewMedia lets the editors and the board browse the library.
var ViewMedia = ability.New("MediaPolicy", "view_any", func(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() || user.Role == models.RoleViewer {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.editors_keep_images"))
})

// Images arrive through the rich editor of the article that shows them.
var createMedia = ability.New("MediaPolicy", "create", func(ctx context.Context, _ *models.User) error {
	return auth.Deny(models.Records.Message(ctx, "refusals.attach_from_editor"))
})

// UpdateMedia lets the editors rename an image.
var UpdateMedia = ability.NewRecord("MediaPolicy", "update", func(ctx context.Context, user *models.User, _ *stores.MediaFile) error {
	return keepsImages(ctx, user)
})

// DeleteMedia lets the editors delete an image that no article shows, so
// that no article loses a picture.
var DeleteMedia = ability.NewRecord("MediaPolicy", "delete", func(ctx context.Context, user *models.User, file *stores.MediaFile) error {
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
})

func keepsImages(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.editors_keep_images"))
}
