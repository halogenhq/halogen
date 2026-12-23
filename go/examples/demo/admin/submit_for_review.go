package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// SubmitForReview hands a draft to the editors: its stage moves from Draft
// to In review, where an editor picks it up. One action of every resource of
// the posts, written once: writers run it from a draft's row on Posts in
// /admin, and from the primary button of a draft's edit page in the portal.
// Its rule, its confirmation and its toast are the same wherever it runs.
type SubmitForReview struct{}

// Definition asks the writer to confirm, naming the post.
func (SubmitForReview) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Submit for review").PastLabel("Submitted it for review").
		RequiresConfirmation().
		ModalDescriptionFunc(func(_ context.Context, post *models.Post) i18n.Label {
			return i18n.LabelWith("The editors review “:title” before it's published.", "title", post.Title)
		})
}

// Authorize lets a writer send a draft that they may edit, and nothing that
// the editors already have.
func (SubmitForReview) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	switch post.Stage {
	case models.StageDraft:
		return policies.UpdatePost(post)(ctx, user)
	case models.StageInReview:
		return auth.Deny(lang.Get(ctx, "The post is already in review."))
	case models.StagePitch:
		return auth.Deny(lang.Get(ctx, "An editor commissions a pitch before it's written."))
	}

	return auth.Deny(lang.Get(ctx, "The post is already reviewed."))
}

// Handle moves the draft to review.
func (SubmitForReview) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, post, db.Values{"stage": models.StageInReview}); err != nil {
		return nil, err
	}

	return action.Notify(halogen.NewNotification(lang.Get(ctx, "Sent for review.")).Body(post.Title).Status(schema.StatusSuccess)), nil
}
