package admin

import (
	"context"

	"go.laravel.com/storage"

	"demo/models"
)

// deleteCover takes the licensed cover of a deleted post off the private
// disk.
func deleteCover(ctx context.Context, p *models.Post) error {
	if p.Cover == nil {
		return nil
	}

	return storage.Use("local").Delete(ctx, *p.Cover)
}
