package admin

//#region extending/custom-components/related-uploads
import (
	"context"
	"fmt"

	laravel "go.laravel.com"
	"go.laravel.com/storage"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// Certificates are the safety certificates that the team adds to a product.
type Certificates struct{}

// Load starts each form without files.
func (Certificates) Load(_ context.Context, products []*models.Product) ([][]string, error) {
	return make([][]string, len(products)), nil
}

// Check refuses a token whose file is gone.
func (Certificates) Check(ctx context.Context, _ *models.Product, tokens []string, check *form.Check) error {
	for place, token := range tokens {
		upload, err := check.Upload(ctx, token)
		if err != nil {
			return err
		}
		if upload == nil {
			var invalid validation.Errors
			invalid.Add(fmt.Sprintf("%s.%d", check.Field, place), "Upload this file again.")
			return &web.InputError{Fields: invalid}
		}
	}

	return nil
}

// Save stores each file in the product's directory.
func (Certificates) Save(ctx context.Context, product *models.Product, tokens []string, save *form.Save) (*form.Change, error) {
	var names []string
	for _, token := range tokens {
		name, err := storeCertificate(ctx, product, token, save)
		if err != nil {
			return nil, err
		}
		names = append(names, name)
	}
	if len(names) == 0 {
		return nil, nil
	}

	return &form.Change{New: names}, nil
}

func storeCertificate(ctx context.Context, product *models.Product, token string, save *form.Save) (string, error) {
	upload, err := save.Upload(ctx, token)
	if err != nil {
		return "", err
	}
	file, err := upload.Open(ctx)
	if err != nil {
		return "", err
	}
	defer func() { _ = file.Close() }()

	disk := storage.Use("local")
	path := fmt.Sprintf("certificates/%d/%s.pdf", product.ID, str.Random(40))
	save.OnRollback(func(ctx context.Context) {
		if err := disk.Delete(ctx, path); err != nil {
			laravel.Report(ctx, err)
		}
	})

	return upload.Name(), disk.WriteStream(ctx, path, file)
}

//#endregion extending/custom-components/related-uploads
