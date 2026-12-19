package seeders

import (
	"context"

	"go.laravel.com/model"

	"demo/admin"
	"demo/models"
)

// Each member holds their persona's role in every title, and Linh Tran the
// editor-in-chief's, who took the Activity page from the viewers' role: the
// board reads the magazine, not who changed what.
func roles(ctx context.Context) error {
	personas := admin.PersonasOf(ctx)
	staff, err := model.Query[models.User]().OrderBy("id").Get(ctx)
	if err != nil {
		return err
	}
	for _, member := range staff {
		if err := personas.Give(ctx, &member); err != nil {
			return err
		}
	}
	linh, err := member(ctx, "test@example.com")
	if err != nil {
		return err
	}
	if err := personas.Appoint(ctx, &linh); err != nil {
		return err
	}

	return personas.Narrow(ctx, models.RoleViewer, "AdminPolicy::view_activity")
}
