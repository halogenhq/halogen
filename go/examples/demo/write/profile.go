package write

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// Byline is what a writer's portal profile edits: the name printed under
// their articles.
type Byline struct {
	Name string `json:"name"`
}

// ProfilePage is a writer's own page in the portal, first in its user menu:
// their byline, and their AI access, the tokens with which an AI client such
// as Claude Code reads their drafts as them through the portal's MCP server.
// A token of the portal reaches their drafts alone: the newsroom's MCP server
// and API refuse it, as the portal refuses the newsroom's.
func ProfilePage() *halogen.Page[Byline, models.User] {
	return halogen.NewPage[Byline](Words.Label(PortalProfile), policies.ViewPortal).
		Form(func(b *Byline) *form.Form {
			return form.New(
				form.NewTextInput(&b.Name).Required().MaxLength(255).HelperText(Words.Label(PortalSignUpByline)),
				form.NewAIAccess(),
			)
		}).
		MountFunc(func(_ context.Context, user *models.User) (*Byline, error) {
			return &Byline{Name: user.Name}, nil
		}).
		SubmitFunc(func(ctx context.Context, user *models.User, byline Byline) (*halogen.Notification, error) {
			if err := model.Update(ctx, user, db.Values{"name": byline.Name}); err != nil {
				return nil, err
			}

			return halogen.NewNotification(Words.Label(PortalProfileSaved)).Status(schema.StatusSuccess), nil
		})
}
