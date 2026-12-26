package backup

import (
	"cmp"
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io"
	"net/http"
	"path"
	"slices"
	"strings"
	"time"

	spatie "github.com/spatie/laravel-backup-go"
	"go.laravel.com/config"
	"go.laravel.com/lang"
	"go.laravel.com/storage"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
)

// Archive is an archive on a disk, as it was read.
type Archive struct {
	// ID is a hash of the disk and the path under the application's key.
	ID string `json:"id"`
	// Name is the file's name.
	Name string `json:"name"`
	// Backup is the backup's name, the directory of its archives.
	Backup string    `json:"backup"`
	Disk   string    `json:"disk"`
	Size   int64     `json:"size"`
	MadeAt time.Time `json:"made_at"`
	// IsNewest reports whether it is the newest of its destination.
	IsNewest bool `json:"is_newest"`

	stored spatie.Backup
}

// The disk that laravel-backup keeps the archive on, which its ResolveDisk may
// make.
func (a *Archive) disk(ctx context.Context) (spatie.Disk, error) {
	return spatie.From(ctx).Disk(ctx, "", a.Disk)
}

func (a *Archive) open(ctx context.Context) (io.ReadCloser, error) {
	disk, err := a.disk(ctx)
	if err != nil {
		return nil, err
	}
	// spatie.Disk writes and deletes, and doesn't ask a disk to read.
	readable, ok := disk.(interface {
		ReadStream(ctx context.Context, path string) (*storage.File, error)
	})
	if !ok {
		return nil, fmt.Errorf("halogen-backup: the disk %q has no ReadStream to download from", a.Disk)
	}

	return readable.ReadStream(ctx, a.stored.Path)
}

func (a *Archive) delete(ctx context.Context) error {
	disk, err := a.disk(ctx)
	if err != nil {
		return err
	}

	return disk.Delete(ctx, a.stored.Path)
}

func archivesOf(ctx context.Context, statuses []spatie.Status) []Archive {
	var archives []Archive
	for _, status := range statuses {
		for i, stored := range status.Backups {
			archives = append(archives, Archive{
				ID:   idOf(ctx, status.Disk, stored.Path),
				Name: path.Base(stored.Path), Backup: status.Name, Disk: status.Disk,
				Size: stored.Size, MadeAt: stored.Date, IsNewest: i == 0, stored: stored,
			})
		}
	}

	return archives
}

func idOf(ctx context.Context, disk, path string) string {
	mac := hmac.New(sha256.New, []byte(config.From(ctx).App.Key))
	mac.Write([]byte(disk + ":" + path))

	return hex.EncodeToString(mac.Sum(nil))
}

// Archives lists, finds and deletes the archives of every monitored
// destination.
type Archives[U User] struct{}

// Capabilities returns the columns that the list sorts by, and that it
// searches.
func (Archives[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id", "name", "disk", "size", "made_at"}, Searchable: true}
}

// Records returns the page of archives that query asks for.
func (Archives[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[Archive], error) {
	var page halogen.SourcePage[Archive]
	statuses, err := destinations(ctx)
	if err != nil {
		return page, err
	}
	search := strings.ToLower(query.Search)
	found := slices.DeleteFunc(archivesOf(ctx, statuses), func(a Archive) bool {
		return !strings.Contains(strings.ToLower(a.Name+"\n"+a.Backup+"\n"+a.Disk), search)
	})
	slices.SortFunc(found, func(a, b Archive) int {
		for _, sort := range query.Sort {
			order := compare(a, b, sort.Name)
			if sort.Descending {
				order = -order
			}
			if order != 0 {
				return order
			}
		}

		return 0
	})
	page.Total = new(len(found))
	start := min(query.Offset(), len(found))
	page.Rows = found[start:min(start+query.PerPage, len(found))]

	return page, nil
}

func compare(a, b Archive, column string) int {
	switch column {
	case "name":
		return cmp.Compare(a.Name, b.Name)
	case "disk":
		return cmp.Compare(a.Disk, b.Disk)
	case "size":
		return cmp.Compare(a.Size, b.Size)
	case "made_at":
		return a.MadeAt.Compare(b.MadeAt)
	default:
		return cmp.Compare(a.ID, b.ID)
	}
}

// Find returns the archive whose ID is key, or nil.
func (Archives[U]) Find(ctx context.Context, key string, _ *U) (*Archive, error) {
	statuses, err := destinations(ctx)
	if err != nil {
		return nil, err
	}

	return withID(archivesOf(ctx, statuses), key), nil
}

// Exists reports whether an archive's ID is key. Whoever may list the
// archives finds every one, so one that Find doesn't give is gone.
func (Archives[U]) Exists(ctx context.Context, key string) (bool, error) {
	statuses, err := destinations(ctx)
	if err != nil {
		return false, err
	}

	return withID(archivesOf(ctx, statuses), key) != nil, nil
}

func withID(archives []Archive, id string) *Archive {
	for i := range archives {
		if archives[i].ID == id {
			return &archives[i]
		}
	}

	return nil
}

// Delete deletes the archive, as the disks have it now and whatever the list
// showed, unless it is the newest of its destination.
func (Archives[U]) Delete(ctx context.Context, key string, _ *U) error {
	statuses, err := read(ctx)
	if err != nil {
		return err
	}
	archive := withID(archivesOf(ctx, statuses), key)
	if archive == nil {
		return &web.Error{Status: http.StatusNotFound}
	}
	if archive.IsNewest {
		return web.Errorf(http.StatusConflict, "%s", lang.Get(ctx, "It is the newest archive of its destination."))
	}
	if err := archive.delete(ctx); err != nil {
		return err
	}

	return forget(ctx)
}
