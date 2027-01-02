package assets

import (
	"bytes"
	"context"
	"net/http"
	"os"
	"strings"
	"sync"
	"sync/atomic"

	"github.com/klauspost/compress/gzip"
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/view"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bundle"
)

// PublicFile is a file of the application's public directory that a panel's
// pages load: the host's theme, a stylesheet, or an asset module or a chunk
// of one.
type PublicFile struct {
	// URL is the file's path in the public directory and its URL, such as
	// /build/halogen/theme.css.
	URL string
	// NamedByContent says that the file's name holds a hash of its content,
	// as a chunk's of Vite's does.
	NamedByContent bool
}

// ServePublic serves files at their own URLs, each once in the application,
// through routes that answer before the framework's static files, which go
// out uncompressed and with no Cache-Control.
func ServePublic(app *laravel.Registrar, files []PublicFile) {
	var own []PublicFile
	for _, file := range files {
		if _, taken := take(app, file.URL, ""); !taken {
			own = append(own, file)
		}
	}
	app.Bare(func(route *routing.Router, cfg *config.Config) {
		for _, file := range own {
			route.Get(file.URL, file.handler(cfg.App))
		}
	})
}

// CurrentURL returns url, which a page loads a public file at, with the
// content hash that the file had as the server started as its ?id=. In debug
// mode a build may have rewritten the file since, so the hash is the one that
// the file has now, or the browser would keep the first file for good.
func CurrentURL(ctx context.Context, url string) string {
	path, _, versioned := strings.Cut(url, "?id=")
	app := config.From(ctx).App
	if !versioned || !app.Debug {
		return url
	}
	content, err := os.ReadFile(app.PublicPath(path))
	if err != nil {
		return url
	}

	return path + "?id=" + bundle.ContentHash(content)
}

// VendorURL returns the URL that a page loads an embedded file at: that of
// view.VendorAsset without the request's own address, which behind a proxy
// that the application doesn't trust is the one that the proxy asked for.
func VendorURL(ctx context.Context, namespace, name string) string {
	_, path, _ := strings.Cut(view.VendorAsset(ctx, namespace, name), "/vendor/")

	return "/vendor/" + path
}

func (f PublicFile) handler(app config.App) web.Handler {
	var kept atomic.Pointer[contents]

	return func(req *web.Request) *web.Response {
		read := kept.Load()
		if read == nil {
			plain, err := os.ReadFile(app.PublicPath(f.URL))
			if err != nil {
				return web.Abort(http.StatusNotFound)
			}
			read = contentsOf(plain)
			// In debug mode a build may rewrite the file while the server runs.
			if !app.Debug {
				kept.Store(read)
			}
		}
		file := bundle.File{Name: f.URL, Hash: read.hash, NamedByContent: f.NamedByContent, Contents: read.plain}
		if app.Debug {
			return file.Serve(req)
		}

		return read.serve(req, file)
	}
}

// Generated is a file that the panel makes as it boots, such as the messages
// of a locale, and serves at its own URL with the file's hash as its ?id=.
type Generated struct {
	name     string
	contents *contents
}

// Generate returns the file name, whose extension gives its content type,
// with the contents plain.
func Generate(name string, plain []byte) Generated {
	return Generated{name: name, contents: contentsOf(plain)}
}

// Hash returns the content hash of the file, the ?id= at which a browser
// keeps it for good.
func (g Generated) Hash() string {
	return g.contents.hash
}

// Serve answers req with the file, which is compressed once. A request whose
// ?id= isn't the file's hash, as of a page that another deploy rendered, gets
// the file too, and the browser asks for it again the next time.
func (g Generated) Serve(req *web.Request) *web.Response {
	return g.contents.serve(req, bundle.File{Name: g.name, Hash: g.contents.hash, Contents: g.contents.plain})
}

type contents struct {
	plain []byte
	hash  string
	// gzip is the file compressed as far as gzip goes, once for every
	// request.
	gzip func() []byte
}

func contentsOf(plain []byte) *contents {
	return &contents{plain: plain, hash: bundle.ContentHash(plain), gzip: sync.OnceValue(func() []byte {
		return compressed(plain)
	})}
}

func (c *contents) serve(req *web.Request, file bundle.File) *web.Response {
	if bundle.Accepts(req.Header, "gzip") {
		file.Contents, file.Encoding = c.gzip(), "gzip"
	}

	return file.Serve(req)
}

func compressed(plain []byte) []byte {
	var body bytes.Buffer
	writer, err := gzip.NewWriterLevel(&body, gzip.BestCompression)
	if err != nil {
		panic(err)
	}
	// A bytes.Buffer takes every write.
	_, _ = writer.Write(plain)
	_ = writer.Close()

	return body.Bytes()
}
