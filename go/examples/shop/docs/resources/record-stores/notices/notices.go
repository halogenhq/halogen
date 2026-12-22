// Package notices holds the store that writes of the page "Custom Data Sources"
// (docs/resources/custom-data-sources.md).
package notices

import (
	"context"
	"net/http"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// Notice is a notice on the storefront, which the website's own application
// keeps.
type Notice struct {
	Key      string `json:"key"`
	Body     string `json:"body"`
	Revision int64  `json:"revision"`
}

// Notices is the storefront's notices.
type Notices struct{}

// Capabilities says that the notices neither search nor sort.
func (Notices) Capabilities() halogen.SourceCapabilities { return halogen.SourceCapabilities{} }

// Records lists the notices by key.
func (Notices) Records(ctx context.Context, q halogen.SourceQuery, _ *models.User) (halogen.SourcePage[Notice], error) {
	rows, err := db.Table("storefront_notices").OrderBy("key").Offset(q.Offset()).Limit(q.Limit()).Get[Notice](ctx)

	return halogen.SourcePage[Notice]{Rows: rows}, err
}

//#region resources/custom-data-sources/write

// Find returns the notice whose key is key, or nil when there is none.
func (Notices) Find(ctx context.Context, key string, _ *models.User) (*Notice, error) {
	found, err := db.Table("storefront_notices").WhereEq("key", key).Limit(1).Get[Notice](ctx)
	if err != nil || len(found) == 0 {
		return nil, err
	}

	return &found[0], nil
}

// Create adds a notice at its first revision.
func (Notices) Create(ctx context.Context, data *form.FormData[Notice], _ *models.User) (*Notice, error) {
	created := Notice{Key: str.ULID(), Body: data.Record().Body, Revision: 1}
	err := db.Table("storefront_notices").Insert(ctx, db.Values{
		"key": created.Key, "body": created.Body, "revision": created.Revision,
	})

	return &created, err
}

// Version returns the notice's revision, which the edit page sends back.
func (Notices) Version(notice *Notice) string {
	return strconv.FormatInt(notice.Revision, 10)
}

// Update writes the notice unless someone saved it since version.
func (n Notices) Update(ctx context.Context, key, version string, data *form.FormData[Notice], user *models.User) (halogen.Stored[Notice], error) {
	// Revisions start at 1, so a version that isn't one matches none.
	revision, _ := strconv.ParseInt(version, 10, 64)
	written, err := db.Table("storefront_notices").
		WhereEq("key", key).
		WhereEq("revision", revision).
		Update(ctx, db.Values{"body": data.Record().Body, "revision": revision + 1})
	if err != nil {
		return halogen.Stored[Notice]{}, err
	}
	current, err := n.Find(ctx, key, user)
	if err != nil {
		return halogen.Stored[Notice]{}, err
	}
	if current == nil {
		return halogen.Stored[Notice]{}, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return halogen.Stored[Notice]{Record: current, Stale: written == 0}, nil
}

// Exists reports whether the store holds a notice whose key is key.
func (Notices) Exists(ctx context.Context, key string) (bool, error) {
	return db.Table("storefront_notices").WhereEq("key", key).Exists(ctx)
}

//#endregion resources/custom-data-sources/write
