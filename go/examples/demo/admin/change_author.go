package admin

import (
	"context"
	"net/http"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// ChangeAuthorInput is the writer that ChangeAuthor hands a post to.
type ChangeAuthorInput struct {
	UserID int64        `json:"user_id"`
	User   *models.User `json:"user,omitzero" model:"belongs_to"`
}

// ChangeAuthor hands a post over to another writer, chosen among the staff,
// at most five times a minute for each post. Its modal opens on the post's
// current author. The new author finds it in their notifications, and
// handing a post to the writer who already has it is refused.
type ChangeAuthor struct {
	// The new author's notification opens its edit page.
	posts *Resource[models.Post]
}

// Definition asks for the new author, starting from the current one.
func (ChangeAuthor) Definition(d *action.Definition[models.Post, ChangeAuthorInput]) *action.Definition[models.Post, ChangeAuthorInput] {
	return d.Label(newsroom.Words.Label("posts.change_author")).
		Icon(schema.IconUserPen).
		Schema(func(in *ChangeAuthorInput) []form.Component {
			return []form.Component{form.NewSelect(&in.UserID).Relationship(&in.User, "name").Label(newsroom.Words.Label("posts.new_author")).Required()}
		}).
		FillFunc(func(_ context.Context, post *models.Post) (ChangeAuthorInput, error) {
			return ChangeAuthorInput{UserID: post.UserID}, nil
		}).
		ModalHeading(newsroom.Words.Label("posts.change_author_heading")).
		ModalDescription(newsroom.Words.Label("posts.change_author_description")).
		ModalSubmitActionLabel(newsroom.Words.Label("posts.change_author")).
		ModalIcon(schema.IconUserPen).
		ModalWidth(schema.WidthMD).
		RateLimit(rate.PerMinute(5))
}

// Authorize lets an editor hand any post over.
func (ChangeAuthor) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	return policies.ChangeAuthor(post)(ctx, user)
}

// Handle hands post to the chosen writer. Their notification is stored in
// the action's transaction, so a change that rolls back notifies nobody.
func (c ChangeAuthor) Handle(ctx context.Context, post *models.Post, user *models.User, input ChangeAuthorInput) (*action.Result, error) {
	author, err := model.Find[models.User](ctx, input.UserID)
	if err != nil {
		return nil, err
	}
	if post.UserID == author.ID {
		return nil, web.Errorf(http.StatusConflict, "%s", newsroom.Words.MessageWith(ctx, "posts.already_writes", map[string]string{"name": author.Name}))
	}
	if err := model.Update(ctx, post, db.Values{"user_id": author.ID}); err != nil {
		return nil, err
	}
	if author.ID != user.ID {
		yours, err := openThePost(ctx, c.posts, halogen.NewNotification(newsroom.Words.Label("posts.notifications.yours")), post)
		if err != nil {
			return nil, err
		}
		if err := yours.Icon(schema.IconUserPen).SendToDatabase(ctx, author); err != nil {
			return nil, err
		}
	}

	return action.Success(newsroom.Words.Message(ctx, "posts.author_changed")), nil
}
