package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyTags lets the staff but contributors list the tags: an editor tags
// a contributor's posts.
var ViewAnyTags = ability.New("PostTagPolicy", "view_any", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleContributor {
		return auth.Deny(models.Records.Message(ctx, "refusals.editor_tags_posts"))
	}

	return nil
})

// CreateTag lets the editors, who curate the tags, add one.
var CreateTag = ability.New("PostTagPolicy", "create", editors("refusals.editors_curate_tags"))

// UpdateTag lets the editors rename a tag, and attach it to a post or detach
// it from one.
var UpdateTag = ability.NewRecord("PostTagPolicy", "update", func(ctx context.Context, user *models.User, _ *models.Tag) error {
	return editors("refusals.editors_curate_tags")(ctx, user)
})

// DeleteTag lets the editors delete a tag.
var DeleteTag = ability.NewRecord("PostTagPolicy", "delete", func(ctx context.Context, user *models.User, _ *models.Tag) error {
	return editors("refusals.editors_curate_tags")(ctx, user)
})

// ViewAnyCategories lets the staff but contributors list the sections: an
// editor files a contributor's posts.
var ViewAnyCategories = ability.New("CategoryPolicy", "view_any", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleContributor {
		return auth.Deny(models.Records.Message(ctx, "refusals.editor_files_posts"))
	}

	return nil
})

// ViewCategory lets the staff but contributors open a section.
var ViewCategory = ability.NewRecord("CategoryPolicy", "view", func(_ context.Context, user *models.User, _ *models.Category) error {
	return auth.Allow(user.Role != models.RoleContributor)
})

// CreateCategory lets the editors, who keep the sections, add one.
var CreateCategory = ability.New("CategoryPolicy", "create", editors("refusals.editors_keep_sections"))

// UpdateCategory lets the editors change a section.
var UpdateCategory = ability.NewRecord("CategoryPolicy", "update", func(ctx context.Context, user *models.User, _ *models.Category) error {
	return editors("refusals.editors_keep_sections")(ctx, user)
})

// DeleteCategory lets the editors delete a section.
var DeleteCategory = ability.NewRecord("CategoryPolicy", "delete", func(ctx context.Context, user *models.User, _ *models.Category) error {
	return editors("refusals.editors_keep_sections")(ctx, user)
})

// ReorderCategories lets the editors put the sections in the order of the
// website's menu.
var ReorderCategories = ability.New("CategoryPolicy", "reorder", editors("refusals.editors_keep_sections"))
