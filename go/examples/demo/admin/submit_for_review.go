package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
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
	return d.Label(newsroom.Words.Label("posts.submit_for_review")).
		RequiresConfirmation().
		ModalDescriptionFunc(func(_ context.Context, post *models.Post) i18n.Label {
			return newsroom.Words.LabelWith("posts.submit_for_review_description", map[string]string{"title": post.Title})
		})
}

// Authorize lets a writer send a draft that they may edit, and nothing that
// the editors already have.
func (SubmitForReview) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	switch post.Stage {
	case models.StageDraft:
		return policies.UpdatePost(post)(ctx, user)
	case models.StageInReview:
		return auth.Deny(models.Records.Message(ctx, "refusals.already_in_review"))
	case models.StagePitch:
		return auth.Deny(models.Records.Message(ctx, "refusals.pitch_commissioned"))
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.already_reviewed"))
}

// Handle moves the draft to review.
func (SubmitForReview) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, post, db.Values{"stage": models.StageInReview}); err != nil {
		return nil, err
	}

	return action.Notify(halogen.NewNotification(newsroom.Words.Message(ctx, "posts.sent_for_review")).Body(post.Title).Status(schema.StatusSuccess)), nil
}
