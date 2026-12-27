package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyTags lets the staff but contributors list the tags: an editor tags
// a contributor's posts.
var ViewAnyTags = ability.New("PostTagPolicy", "view_any", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleContributor {
		return auth.Deny(lang.Get(ctx, "An editor tags your posts"))
	}

	return nil
})

// CreateTag lets the editors, who curate the tags, add one.
var CreateTag = ability.New("PostTagPolicy", "create", editors("The editors curate the tags"))

// UpdateTag lets the editors rename a tag, and attach it to a post or detach
// it from one.
var UpdateTag = ability.NewRecord("PostTagPolicy", "update", func(ctx context.Context, user *models.User, _ *models.Tag) error {
	return editors("The editors curate the tags")(ctx, user)
})

// DeleteTag lets the editors delete a tag.
var DeleteTag = ability.NewRecord("PostTagPolicy", "delete", func(ctx context.Context, user *models.User, _ *models.Tag) error {
	return editors("The editors curate the tags")(ctx, user)
})

// ViewAnyCategories lets the staff but contributors list the sections: an
// editor files a contributor's posts.
var ViewAnyCategories = ability.New("CategoryPolicy", "view_any", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleContributor {
		return auth.Deny(lang.Get(ctx, "An editor files your posts"))
	}

	return nil
})

// ViewCategory lets the staff but contributors open a section.
var ViewCategory = ability.NewRecord("CategoryPolicy", "view", func(_ context.Context, user *models.User, _ *models.Category) error {
	return auth.Allow(user.Role != models.RoleContributor)
})

// CreateCategory lets the editors, who keep the sections, add one.
var CreateCategory = ability.New("CategoryPolicy", "create", editors("The editors keep the sections"))

// UpdateCategory lets the editors change a section.
var UpdateCategory = ability.NewRecord("CategoryPolicy", "update", func(ctx context.Context, user *models.User, _ *models.Category) error {
	return editors("The editors keep the sections")(ctx, user)
})

// DeleteCategory lets the editors delete a section.
var DeleteCategory = ability.NewRecord("CategoryPolicy", "delete", func(ctx context.Context, user *models.User, _ *models.Category) error {
	return editors("The editors keep the sections")(ctx, user)
})

// ReorderCategories lets the community team, who hear what the readers look
// for, put the website's menu in that order.
var ReorderCategories = ability.New("CategoryPolicy", "reorder", func(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The editors keep the sections"))
})
