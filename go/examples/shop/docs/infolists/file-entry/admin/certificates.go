package admin

//#region infolists/file-entry/loaded
import (
	"context"
	"fmt"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// CertificatesInfolist lists the product's safety certificates.
func CertificatesInfolist(*models.Product) *entries.Infolist {
	return entries.New(
		entries.NewLoadedFileEntry("certificates", func(p *models.Product) int64 { return p.ID }, certificates).
			Disk("local"),
	)
}

// certificates lists the files in the directory of each product.
func certificates(ctx context.Context, products []int64) (map[int64][]entries.EntryFile, error) {
	files := make(map[int64][]entries.EntryFile)
	for _, id := range products {
		for path, err := range storage.Use("local").Files(ctx, fmt.Sprintf("certificates/%d", id)) {
			if err != nil {
				return nil, err
			}
			name := fmt.Sprintf("Certificate %d.pdf", len(files[id])+1)
			files[id] = append(files[id], entries.EntryFile{Path: path, Name: name})
		}
	}

	return files, nil
}

//#endregion infolists/file-entry/loaded
