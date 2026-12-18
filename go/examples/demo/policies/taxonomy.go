package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// TagPolicy says who keeps the posts' tags.
type TagPolicy struct{}

// Tags is the tags' policy.
var Tags TagPolicy

// ViewAny lets the staff but contributors list the tags: an editor tags
// a contributor's posts.
func (TagPolicy) ViewAny() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role == models.RoleContributor {
			return auth.Deny(models.Records.Message(ctx, "refusals.editor_tags_posts"))
		}

		return nil
	}
}

// Create lets the editors, who curate the tags, add one.
func (TagPolicy) Create() auth.Ability[models.User] {
	return editors("refusals.editors_curate_tags")
}

// Update lets the editors rename a tag, and attach it to a post or detach
// it from one.
func (TagPolicy) Update(*models.Tag) auth.Ability[models.User] {
	return editors("refusals.editors_curate_tags")
}

// Delete lets the editors delete a tag.
func (TagPolicy) Delete(*models.Tag) auth.Ability[models.User] {
	return editors("refusals.editors_curate_tags")
}

// CategoryPolicy says who keeps the posts' categories.
type CategoryPolicy struct{}

// Categories is the categories' policy.
var Categories CategoryPolicy

// ViewAny lets the staff but contributors list the sections: an
// editor files a contributor's posts.
func (CategoryPolicy) ViewAny() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role == models.RoleContributor {
			return auth.Deny(models.Records.Message(ctx, "refusals.editor_files_posts"))
		}

		return nil
	}
}

// View lets the staff but contributors open a section.
func (CategoryPolicy) View(*models.Category) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role != models.RoleContributor)
	}
}

// Create lets the editors, who keep the sections, add one.
func (CategoryPolicy) Create() auth.Ability[models.User] {
	return editors("refusals.editors_keep_sections")
}

// Update lets the editors change a section.
func (CategoryPolicy) Update(*models.Category) auth.Ability[models.User] {
	return editors("refusals.editors_keep_sections")
}

// Delete lets the editors delete a section.
func (CategoryPolicy) Delete(*models.Category) auth.Ability[models.User] {
	return editors("refusals.editors_keep_sections")
}

// Reorder lets the editors put the sections in the order of the
// website's menu.
func (CategoryPolicy) Reorder() auth.Ability[models.User] {
	return editors("refusals.editors_keep_sections")
}
