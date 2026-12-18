package admin

import (
	"context"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// CopyCategoryToSelected files a series under the source post's section.
type CopyCategoryToSelected struct{}

// CopyCategoryInput names the selected posts within the writer's scope.
type CopyCategoryInput struct {
	Posts []int64 `json:"posts"`
}

// Definition offers the action on posts with a category.
func (CopyCategoryToSelected) Definition(d *action.Definition[models.Post, CopyCategoryInput]) *action.Definition[models.Post, CopyCategoryInput] {
	return d.Label(newsroom.Words.Label("posts.copy_category")).Icon(schema.IconFolderInput).RequiresConfirmation().
		ModalDescription(newsroom.Words.Label("posts.copy_category_description")).ModalSubmitActionLabel(newsroom.Words.Label("posts.copy_category_submit")).
		AccessSelectedRecords(func(in *CopyCategoryInput) *[]int64 { return &in.Posts }).
		VisibleFunc(func(p *models.Post) bool { return p.CategoryID != nil })
}

// Authorize requires permission to edit the source.
func (CopyCategoryToSelected) Authorize(ctx context.Context, u *models.User, p *models.Post) error {
	return policies.Posts.Update(p)(ctx, u)
}

// Handle checks each target before changing its section.
func (CopyCategoryToSelected) Handle(ctx context.Context, p *models.Post, u *models.User, input CopyCategoryInput) (*action.Result, error) {
	posts, err := model.Query[models.Post]().WhereEq("publication_id", p.PublicationID).WhereIn("id", input.Posts).Get(ctx)
	if err != nil {
		return nil, err
	}
	copied, skipped := 0, 0
	for i := range posts {
		other := &posts[i]
		if other.ID == p.ID {
			continue
		}
		if policies.Posts.Update(other)(ctx, u) != nil {
			skipped++
			continue
		}
		if err := model.Update(ctx, other, db.Values{"category_id": p.CategoryID, "subcategory_id": p.SubcategoryID}); err != nil {
			return nil, err
		}
		copied++
	}
	counts := map[string]string{"copied": strconv.Itoa(copied), "skipped": strconv.Itoa(skipped)}
	if skipped > 0 {
		return action.Success(newsroom.Words.MessageWith(ctx, "posts.category_copied_skipping", counts)), nil
	}
	return action.Success(newsroom.Words.MessageWith(ctx, "posts.category_copied", counts)), nil
}
