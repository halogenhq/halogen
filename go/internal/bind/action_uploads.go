package bind

import (
	"context"
	"errors"

	"halogenhq.dev/halogen/internal/files"
)

// TakeUpload takes the upload that token names for the action's run on ctx,
// or returns a web.InputError under its field.
type TakeUpload func(ctx context.Context, token string) (files.Token, error)

type takeUploadKey struct{}

// TakingUploads returns ctx, on which an action's run takes with take the
// files that its modal uploaded through custom fields.
func TakingUploads(ctx context.Context, take TakeUpload) context.Context {
	return context.WithValue(ctx, takeUploadKey{}, take)
}

// UploadOf takes the upload that token names for the run on ctx, and fails
// outside a run whose modal uploads through a custom field.
func UploadOf(ctx context.Context, token string) (files.Token, error) {
	take, ok := ctx.Value(takeUploadKey{}).(TakeUpload)
	if !ok {
		return files.Token{}, errors.New("halogen: form.TakeUpload takes a file that the running action's modal uploaded through a custom field with Uploads, and no such action runs on this context")
	}

	return take(ctx, token)
}
