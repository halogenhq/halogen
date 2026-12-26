package medialibrary

import (
	"context"
	"errors"
	"net/http"
	"time"

	spatie "github.com/spatie/laravel-medialibrary-go"
	"go.laravel.com/db"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// The plugin's route of a private file whose disk signs no URL, the
// original's without a conversion.
const (
	filePath  = "/media-library/files/{media}/{conversion?}"
	fileRoute = "media-library.files.show"
)

// linkLifetime is how long a private file's link works, as a private
// FileUpload's does.
const linkLifetime = 30 * time.Minute

// links are the URLs that a page shows for media: a public collection's, and
// a private one's for thirty minutes.
type links struct {
	library    *spatie.Library
	visibility schema.FileVisibility
}

func newLinks(ctx context.Context, visibility schema.FileVisibility) *links {
	return &links{library: spatie.From(ctx), visibility: visibility}
}

// preview returns what previews m: its conversion once it exists, else the
// original for an image that the browser draws, else nil. A conversion that
// isn't generated yet has no file to answer with.
func (l *links) preview(ctx context.Context, m spatie.Media, conversion string) (*string, error) {
	if conversion == "" || !m.HasGeneratedConversion(conversion) {
		return l.original(ctx, m)
	}
	link, err := l.url(ctx, m, conversion)
	if err != nil {
		return nil, err
	}

	return &link, nil
}

// original returns the original of an image that the browser draws, which
// the image editor crops, or nil.
func (l *links) original(ctx context.Context, m spatie.Media) (*string, error) {
	if !isDrawable(m.MIMEType) {
		return nil, nil
	}
	link, err := l.url(ctx, m, "")
	if err != nil {
		return nil, err
	}

	return &link, nil
}

// url returns the disk's permanent URL of a public file, the disk's own URL
// that expires where it signs one, as S3 and a local disk with a mount do,
// and otherwise the plugin's route, signed with the application's key, which
// streams the file.
func (l *links) url(ctx context.Context, m spatie.Media, conversion string) (string, error) {
	disk, _, err := l.library.Path(m, conversion)
	if err != nil {
		return "", err
	}
	if l.visibility == schema.FileVisibilityPublic || l.visibility == "" && disk == "public" {
		return l.library.URL(ctx, m, conversion)
	}
	link, err := l.library.TemporaryURL(ctx, m, conversion, linkLifetime)
	if !errors.Is(err, errors.ErrUnsupported) {
		return link, err
	}
	params := []any{"media", m.ID}
	if conversion != "" {
		params = append(params, "conversion", conversion)
	}

	return urls.TemporarySignedRoute(ctx, fileRoute, linkLifetime, params...)
}

// isDrawable reports whether a browser draws an image of mimeType in an img.
// SVG is left out, since the plugin's route would serve it from the
// application's origin.
func isDrawable(mimeType string) bool {
	switch mimeType {
	case "image/jpeg", "image/png", "image/gif", "image/webp", "image/avif", "image/bmp":
		return true
	}

	return false
}

// serve answers GET /media-library/files/{media}/{conversion?}, behind a
// signature that only a page of a reader who may see the media hands out: a
// private media's conversion once it exists, or its original when the
// browser draws it.
func serve(r *web.Request) *web.Response {
	id, err := r.PathInt("media")
	if err != nil {
		return web.Fail(err)
	}
	library := spatie.From(r)
	m, err := library.Find(r, id)
	if db.IsNotFound(err) {
		return web.Abort(http.StatusNotFound)
	}
	if err != nil {
		return web.Fail(err)
	}
	conversion := r.PathValue("conversion")
	served := isDrawable(m.MIMEType)
	if conversion != "" {
		served = m.HasGeneratedConversion(conversion)
	}
	if !served {
		return web.Abort(http.StatusNotFound)
	}

	return library.Download(r, m, conversion, true)
}
