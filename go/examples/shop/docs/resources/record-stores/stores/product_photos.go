// Package stores holds the record store of the Go edition's page "Build a
// resource over other data" (docs/go/resources/record-stores.md).
package stores

//#region resources/record-stores/1
import (
	"cmp"
	"context"
	"net/http"
	"path"
	"slices"
	"strings"

	"go.laravel.com/storage"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
)

// ProductPhoto is a product photo, named by its file name in the public
// disk's products/ folder.
type ProductPhoto struct {
	Name string `json:"name"`
	// Size is the file's size, in bytes.
	Size int64 `json:"size"`
}

// ProductPhotos is the photos that the product form uploads to the public
// disk's products/ folder.
type ProductPhotos struct{}

// photo returns the photo named name, or nil when no file of the folder has
// that name.
func photo(ctx context.Context, disk *storage.Disk, name string) (*ProductPhoto, error) {
	if name == "" || strings.HasPrefix(name, ".") || strings.ContainsAny(name, `/\`) {
		return nil, nil
	}
	file := "products/" + name
	missing, err := disk.Missing(ctx, file)
	if err != nil || missing {
		return nil, err
	}
	size, err := disk.Size(ctx, file)
	if err != nil {
		return nil, err
	}

	return &ProductPhoto{Name: name, Size: size}, nil
}

// Capabilities says that the photos search their names, and sort by name
// and size.
func (ProductPhotos) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name", "size"}, Searchable: true}
}

// Records lists the folder's photos that the search finds, in the requested
// order, and then by name.
func (ProductPhotos) Records(ctx context.Context, q halogen.SourceQuery, _ *models.User) (halogen.SourcePage[ProductPhoto], error) {
	disk := storage.Use("public")
	search := strings.ToLower(q.Search)
	var photos []ProductPhoto
	for file, err := range disk.Files(ctx, "products") {
		if err != nil {
			return halogen.SourcePage[ProductPhoto]{}, err
		}
		name := path.Base(file)
		if !strings.Contains(strings.ToLower(name), search) {
			continue
		}
		found, err := photo(ctx, disk, name)
		if err != nil {
			return halogen.SourcePage[ProductPhoto]{}, err
		}
		if found != nil {
			photos = append(photos, *found)
		}
	}
	slices.SortFunc(photos, func(a, b ProductPhoto) int {
		for _, level := range q.Sort {
			order := cmp.Compare(a.Name, b.Name)
			if level.Name == "size" {
				order = cmp.Compare(a.Size, b.Size)
			}
			if level.Descending {
				order = -order
			}
			if order != 0 {
				return order
			}
		}
		return cmp.Compare(a.Name, b.Name)
	})
	total := len(photos)
	start := min(q.Offset(), total)

	return halogen.SourcePage[ProductPhoto]{Rows: photos[start:min(start+q.PerPage, total)], Total: &total}, nil
}

// Find returns the photo named key, or nil when key names none.
func (ProductPhotos) Find(ctx context.Context, key string, _ *models.User) (*ProductPhoto, error) {
	return photo(ctx, storage.Use("public"), key)
}

// Delete deletes the photo named key.
func (ProductPhotos) Delete(ctx context.Context, key string, _ *models.User) error {
	disk := storage.Use("public")
	found, err := photo(ctx, disk, key)
	if err != nil {
		return err
	}
	if found == nil {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}

	return disk.Delete(ctx, "products/"+key)
}

//#endregion resources/record-stores/1
