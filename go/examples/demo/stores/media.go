// Package stores reads the magazine's records outside the database.
package stores

import (
	"cmp"
	"context"
	"path"
	"slices"
	"strings"
	"time"
	"unicode"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen"

	"demo/models"
)

// MediaFile describes an image attached to an article.
type MediaFile struct {
	Name       string    `json:"name"`
	Size       int64     `json:"size"`
	ModifiedAt time.Time `json:"modified_at"`
}

// MediaStore lists the newsroom's private article images across both titles.
type MediaStore struct{}

// Capabilities describes how the photo desk can search and order its library.
func (MediaStore) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name", "size", "modified_at"}, Searchable: true}
}

// Records lists images directly in the editor's folder, in the requested order.
func (MediaStore) Records(ctx context.Context, q halogen.SourceQuery, _ *models.User) (halogen.SourcePage[MediaFile], error) {
	disk := storage.Use("local")
	search := strings.ToLower(q.Search)
	var images []MediaFile
	for file, err := range disk.Files(ctx, "posts") {
		if err != nil {
			return halogen.SourcePage[MediaFile]{}, err
		}
		name := strings.TrimPrefix(file, "posts/")
		if strings.HasPrefix(name, ".") || strings.ContainsAny(name, "/\\") || strings.ContainsFunc(name, unicode.IsControl) || !strings.Contains(strings.ToLower(name), search) {
			continue
		}
		switch strings.ToLower(path.Ext(name)) {
		case ".jpg", ".jpeg", ".png", ".webp":
		default:
			continue
		}
		meta, err := disk.Stat(ctx, file)
		if err != nil {
			return halogen.SourcePage[MediaFile]{}, err
		}
		modified := meta.LastModified
		if modified.IsZero() {
			modified = time.Unix(0, 0).UTC()
		}
		images = append(images, MediaFile{Name: name, Size: meta.Size, ModifiedAt: modified})
	}
	slices.SortFunc(images, func(a, b MediaFile) int {
		for _, level := range q.Sort {
			var order int
			switch level.Name {
			case "size":
				order = cmp.Compare(a.Size, b.Size)
			case "modified_at":
				order = a.ModifiedAt.Compare(b.ModifiedAt)
			default:
				order = cmp.Compare(a.Name, b.Name)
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
	total := len(images)
	start := min(q.Offset(), total)
	return halogen.SourcePage[MediaFile]{Rows: images[start:min(start+q.PerPage, total)], Total: &total}, nil
}
