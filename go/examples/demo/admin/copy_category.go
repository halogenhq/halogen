package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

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
	return d.Label("Copy category to selected").PastLabel("Copied the category to other posts").Icon(schema.IconFolderInput).RequiresConfirmation().
		ModalDescription("The selected posts take this post's category and subcategory.").ModalSubmitActionLabel("Copy category").
		AccessSelectedRecords(func(in *CopyCategoryInput) *[]int64 { return &in.Posts }).
		VisibleFunc(func(p *models.Post) bool { return p.CategoryID != nil })
}

// Authorize requires permission to edit the source.
func (CopyCategoryToSelected) Authorize(ctx context.Context, u *models.User, p *models.Post) error {
	return policies.UpdatePost(p)(ctx, u)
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
		if policies.UpdatePost(other)(ctx, u) != nil {
			skipped++
			continue
		}
		if err := model.Update(ctx, other, db.Values{"category_id": p.CategoryID, "subcategory_id": p.SubcategoryID}); err != nil {
			return nil, err
		}
		copied++
	}
	if skipped > 0 {
		return action.Success(lang.Get(ctx, "Copied the category to :copied posts; you may not edit :skipped.", "copied", copied, "skipped", skipped)), nil
	}
	return action.Success(lang.Get(ctx, "Copied the category to :copied posts.", "copied", copied)), nil
}
