package seeders

import (
	"context"

	"go.laravel.com/model"

	"demo/models"
)

// publications seeds the publisher's titles: The Forge, the magazine, with
// its anvil logo on the public disk, and The Anvil, its sister title, which
// shows its initials. Each lists the staff who work for it. The writers work
// for one title, while the section editor, the community manager and the
// board serve both, and the admins run every title without a row.
func publications(ctx context.Context) error {
	if err := store(ctx, "public", "publications/forge.svg"); err != nil {
		return err
	}
	forge := models.Publication{
		Name:      "The Forge",
		Slug:      "forge",
		Tagline:   new("Software, made by the people who make it."),
		Logo:      new("publications/forge.svg"),
		Color:     new("#1447e6"),
		CreatedAt: at(ctx, -900, 9, 0),
	}
	if err := model.Create(ctx, &forge); err != nil {
		return err
	}
	anvil := models.Publication{
		Name:      "The Anvil",
		Slug:      "anvil",
		Tagline:   new("Hardware and the code that runs on it."),
		Color:     new("#c2410c"),
		CreatedAt: at(ctx, -300, 9, 0),
	}
	if err := model.Create(ctx, &anvil); err != nil {
		return err
	}

	if err := attachStaff(ctx, &forge,
		"editor@example.com", "author@example.com", "contributor@example.com",
		"moderator@example.com", "viewer@example.com", "invited@example.com",
	); err != nil {
		return err
	}

	return attachStaff(ctx, &anvil, "editor@example.com", "moderator@example.com", "viewer@example.com")
}

// attachStaff lists the staff members whose emails are emails as working
// for publication, in that order.
func attachStaff(ctx context.Context, publication *models.Publication, emails ...string) error {
	for _, email := range emails {
		user, err := member(ctx, email)
		if err != nil {
			return err
		}
		if err := model.Attach(ctx, publication, "users", user.ID); err != nil {
			return err
		}
	}

	return nil
}
