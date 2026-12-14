// Package stores reads the magazine's records outside the database.
package stores

import (
	"cmp"
	"context"
	"net/http"
	"path"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode"

	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"

	"demo/models"
)

// The Media library's images are the pictures that writers attach to their
// articles in the post's rich editor, which keeps them in the private local
// disk's posts/ folder, as it keeps a post's licensed cover beside them in
// covers/. No table lists them: the folder is the library, which editors
// browse by name, size and date, and whose images they rename and delete
// through the disk, as when they clear out the pictures of an article that
// never ran.
const (
	// mediaDisk is the private disk that the rich editor stores the
	// articles' images on, which the editor and the post's preview show
	// through signed URLs.
	mediaDisk = "local"
	// mediaFolder is the folder of the disk that the rich editor stores the
	// images in, and the library lists.
	mediaFolder = "posts"
)

// MediaFile is an image of the library, named by its file name in the
// folder.
type MediaFile struct {
	// Name is the file's name, such as hanoi-meetup.jpg: a random one as the
	// rich editor stores it, until an editor names it for what it shows.
	Name string `json:"name"`
	// Size is the file's size, in bytes.
	Size int64 `json:"size"`
	// ModifiedAt is when the file was last written.
	ModifiedAt time.Time `json:"modified_at"`
}

// IsShown reports whether an article shows the image, which the library
// then keeps: its delete would leave a hole in the article.
func (f *MediaFile) IsShown(ctx context.Context) (bool, error) {
	posts, err := referring(ctx, f.Name, false)

	return len(posts) > 0, err
}

// MediaStore is the images of the local disk's posts/ folder, which every
// member of staff who may open the library sees alike, under either title:
// the publisher's one photo desk keeps them for both, so the store reads no
// tenant, and an image that an article of either title shows stays.
type MediaStore struct{}

// Capabilities says that the library searches the images' names and sorts
// by name, size and date.
func (MediaStore) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name", "size", "modified_at"}, Searchable: true}
}

// Records lists the folder's images that the search finds, in the requested
// order, and then by name.
func (MediaStore) Records(ctx context.Context, q halogen.SourceQuery, _ *models.User) (halogen.SourcePage[MediaFile], error) {
	disk := storage.Use(mediaDisk)
	search := strings.ToLower(q.Search)
	var images []MediaFile
	for file, err := range disk.Files(ctx, mediaFolder) {
		if err != nil {
			return halogen.SourcePage[MediaFile]{}, err
		}
		name := strings.TrimPrefix(file, mediaFolder+"/")
		if !strings.Contains(strings.ToLower(name), search) {
			continue
		}
		found, err := image(ctx, disk, name)
		if err != nil {
			return halogen.SourcePage[MediaFile]{}, err
		}
		if found != nil {
			images = append(images, *found)
		}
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

// Version returns when the file was last written, to the nanosecond, with
// its size: a save of the image's name from an edit page opened before
// someone replaced the image writes nothing.
func (MediaStore) Version(file *MediaFile) string {
	return strconv.FormatInt(file.ModifiedAt.UnixNano(), 10) + ":" + strconv.FormatInt(file.Size, 10)
}

// Find returns the image named key, or nil when key names none.
func (MediaStore) Find(ctx context.Context, key string, _ *models.User) (*MediaFile, error) {
	return image(ctx, storage.Use(mediaDisk), key)
}

// Update renames the image, keeping its extension, unless another image of
// the library has that name, and follows it into the articles that show it,
// whose save from an edit page opened before the rename is then a stale
// one. It reads the image and the name it takes with the library locked,
// since the disk's Move replaces a file at its destination: two editors who
// give two images one name rename the first, and the second learns that the
// name is taken.
func (s MediaStore) Update(ctx context.Context, key, version string, data *form.FormData[MediaFile], _ *models.User) (stored halogen.Stored[MediaFile], err error) {
	err = locked(ctx, func(ctx context.Context) error {
		stored, err = s.rename(ctx, key, version, data)
		return err
	})

	return stored, err
}

// rename renames the image named key as Update says, with the library
// locked.
func (s MediaStore) rename(ctx context.Context, key, version string, data *form.FormData[MediaFile]) (halogen.Stored[MediaFile], error) {
	disk := storage.Use(mediaDisk)
	current, err := image(ctx, disk, key)
	if err != nil {
		return halogen.Stored[MediaFile]{}, err
	}
	if current == nil {
		return halogen.Stored[MediaFile]{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if version != "" && version != s.Version(current) {
		return halogen.Stored[MediaFile]{Record: current, Stale: true}, nil
	}
	name, sent := data.Get(&data.Record().Name)
	name = strings.TrimSpace(name)
	if !sent || name == current.Name {
		return halogen.Stored[MediaFile]{Record: current}, nil
	}
	if !isImageName(name) || extension(name) != extension(current.Name) {
		return halogen.Stored[MediaFile]{}, invalidName("Give the image a file name without slashes that keeps its extension.")
	}
	taken, err := disk.Exists(ctx, mediaPath(name))
	if err != nil {
		return halogen.Stored[MediaFile]{}, err
	}
	if taken {
		return halogen.Stored[MediaFile]{}, invalidName("Another image of the library has this name.")
	}
	if err := disk.Move(ctx, mediaPath(current.Name), mediaPath(name)); err != nil {
		return halogen.Stored[MediaFile]{}, err
	}
	if err := follow(ctx, current.Name, name); err != nil {
		// The articles still show the image by its old name, which it gets
		// back.
		if back := disk.Move(ctx, mediaPath(name), mediaPath(current.Name)); back != nil {
			return halogen.Stored[MediaFile]{}, back
		}
		return halogen.Stored[MediaFile]{}, err
	}
	renamed, err := image(ctx, disk, name)
	if err != nil {
		return halogen.Stored[MediaFile]{}, err
	}
	if renamed == nil {
		return halogen.Stored[MediaFile]{}, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return halogen.Stored[MediaFile]{Record: renamed}, nil
}

// Delete deletes the image named key, with the library locked, so that it
// never deletes an image that a rename gave the name to meanwhile.
func (MediaStore) Delete(ctx context.Context, key string, _ *models.User) error {
	return locked(ctx, func(ctx context.Context) error {
		disk := storage.Use(mediaDisk)
		found, err := image(ctx, disk, key)
		if err != nil {
			return err
		}
		if found == nil {
			return web.Errorf(http.StatusNotFound, "Not Found")
		}

		return disk.Delete(ctx, mediaPath(key))
	})
}

// libraryLock is how long a rename or a delete holds the library at most,
// and how long another waits for it.
const libraryLock = 30 * time.Second

// locked runs change with the library locked on the application's cache,
// which a database or Redis store shares between servers, and answers a 423
// when another change holds it past libraryLock.
func locked(ctx context.Context, change func(ctx context.Context) error) error {
	return cache.Lock("forge.media-library", libraryLock).BlockRun(ctx, libraryLock, change)
}

// image returns the image named name in the folder, or nil when name isn't
// an image's name or names none.
func image(ctx context.Context, disk *storage.Disk, name string) (*MediaFile, error) {
	if !isImageName(name) {
		return nil, nil
	}
	missing, err := disk.Missing(ctx, mediaPath(name))
	if err != nil || missing {
		return nil, err
	}
	meta, err := disk.Stat(ctx, mediaPath(name))
	if err != nil {
		return nil, err
	}
	modified := meta.LastModified
	if modified.IsZero() {
		modified = time.Unix(0, 0).UTC()
	}

	return &MediaFile{Name: name, Size: meta.Size, ModifiedAt: modified}, nil
}

// mediaPath returns the path on the disk of the image named name.
func mediaPath(name string) string {
	return mediaFolder + "/" + name
}

// reference returns how an article's content holds the image named name:
// its path, in the data-id of its <img>.
func reference(name string) string {
	return `data-id="` + mediaPath(name) + `"`
}

// referring returns the posts whose content shows the image named name,
// locked until the transaction on ctx ends when lock is set. LIKE takes _
// and % as wildcards, so the posts that it finds are checked for the exact
// reference.
func referring(ctx context.Context, name string, lock bool) ([]models.Post, error) {
	query := model.Query[models.Post]().WhereLike("content", "%"+reference(name)+"%", true)
	if lock {
		query = query.LockForUpdate()
	}
	posts, err := query.Get(ctx)

	return slices.DeleteFunc(posts, func(post models.Post) bool {
		return post.Content == nil || !strings.Contains(*post.Content, reference(name))
	}), err
}

// follow points the articles that show the image named from at its new
// name, to, all together or none. The transaction locks them first, so a
// save of one of them waits for the rename and then finds its version
// stale, rather than one of the two writes overwriting the other.
func follow(ctx context.Context, from, to string) error {
	return db.Transaction(ctx, func(ctx context.Context) error {
		posts, err := referring(ctx, from, true)
		if err != nil {
			return err
		}
		for _, post := range posts {
			content := strings.ReplaceAll(*post.Content, reference(from), reference(to))
			if err := model.Update(ctx, &post, db.Values{"content": content, "lock_version": post.LockVersion + 1}); err != nil {
				return err
			}
		}
		return nil
	})
}

// isImageName reports whether name names an image directly in the folder:
// a file name with an image's extension, which leaves the folder through no
// / and hides behind no leading dot.
func isImageName(name string) bool {
	if strings.HasPrefix(name, ".") || strings.ContainsAny(name, "/\\") || strings.ContainsFunc(name, unicode.IsControl) {
		return false
	}
	switch extension(name) {
	case "jpg", "jpeg", "png", "webp":
		return true
	}

	return false
}

// extension returns name's extension, lowercased, or "" for a name with no
// stem before it.
func extension(name string) string {
	ext := path.Ext(name)
	if ext == "" || ext == name {
		return ""
	}

	return strings.ToLower(strings.TrimPrefix(ext, "."))
}

// invalidName returns the failure of a rename to message, on the name field.
func invalidName(message string) error {
	return &web.InputError{Fields: validation.Errors{{Field: "name", Messages: []string{message}}}}
}
