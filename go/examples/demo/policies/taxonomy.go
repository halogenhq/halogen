package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ViewAnyTags lets the staff but contributors list the tags: an editor tags
// a contributor's posts.
func ViewAnyTags() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleContributor {
			return auth.Deny("An editor tags your posts.")
		}

		return nil
	}
}

// CreateTag lets the editors, who curate the tags, add one.
func CreateTag() auth.Ability[models.User] {
	return editors("The editors curate the tags.")
}

// UpdateTag lets the editors rename a tag, and attach it to a post or detach
// it from one.
func UpdateTag(*models.Tag) auth.Ability[models.User] {
	return editors("The editors curate the tags.")
}

// DeleteTag lets the editors delete a tag.
func DeleteTag(*models.Tag) auth.Ability[models.User] {
	return editors("The editors curate the tags.")
}

// ViewAnyCategories lets the staff but contributors list the sections: an
// editor files a contributor's posts.
func ViewAnyCategories() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleContributor {
			return auth.Deny("An editor files your posts.")
		}

		return nil
	}
}

// ViewCategory lets the staff but contributors open a section.
func ViewCategory(*models.Category) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role != models.RoleContributor)
	}
}

// CreateCategory lets the editors, who keep the sections, add one.
func CreateCategory() auth.Ability[models.User] {
	return editors("The editors keep the sections.")
}

// UpdateCategory lets the editors change a section.
func UpdateCategory(*models.Category) auth.Ability[models.User] {
	return editors("The editors keep the sections.")
}

// DeleteCategory lets the editors delete a section.
func DeleteCategory(*models.Category) auth.Ability[models.User] {
	return editors("The editors keep the sections.")
}

// ReorderCategories lets the editors put the sections in the order of the
// website's menu.
func ReorderCategories() auth.Ability[models.User] {
	return editors("The editors keep the sections.")
}
