package policies

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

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
		ViewAny: ViewMedia,
		Create:  createMedia,
		Update:  UpdateMedia,
		Delete:  DeleteMedia,
	}
}

// ViewMedia lets the editors and the board browse the library.
func ViewMedia() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role.CanEdit() || user.Role == models.RoleViewer {
			return nil
		}

		return auth.Deny("The editors keep the articles' images.")
	}
}

// createMedia refuses every image: images arrive through the rich editor of
// the article that shows them.
func createMedia() auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		return auth.Deny("Attach an image to an article from its editor.")
	}
}

// UpdateMedia lets the editors rename an image.
func UpdateMedia(*stores.MediaFile) auth.Ability[models.User] {
	return keepsImages
}

// DeleteMedia lets the editors delete an image that no article shows, so
// that no article loses a picture.
func DeleteMedia(file *stores.MediaFile) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if err := keepsImages(ctx, user); err != nil {
			return err
		}
		shown, err := file.IsShown(ctx)
		if err != nil {
			return err
		}
		if shown {
			return auth.Deny("An article shows this image: take it out of the article first.")
		}

		return nil
	}
}

// keepsImages lets the editors change the library.
func keepsImages(_ context.Context, user *models.User) error {
	if user.Role.CanEdit() {
		return nil
	}

	return auth.Deny("The editors keep the articles' images.")
}
