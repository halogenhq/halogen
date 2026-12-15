package bundle

import (
	"bytes"
	"net/http"
	"strconv"
	"time"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/compression"
)

// File is a script or a stylesheet that a panel's pages load, as a route of
// the panel's serves it: a file of the renderer's bundle or of the host's
// public directory.
type File struct {
	// Name is the file's name, whose extension gives its content type.
	Name string
	// Hash is the content hash of the plain file: its ETag, and the ?id= at
	// which a browser keeps it for good.
	Hash string
	// NamedByContent says that the name holds a hash of the content, as a
	// chunk's of Vite's does, so a browser keeps the file at any URL.
	NamedByContent bool
	// Contents is the body, encoded with Encoding, such as br, or plain when
	// Encoding is empty, which the response compresses for a client that
	// accepts gzip.
	Contents []byte
	Encoding string
}

// Serve answers req with the file, or with a 304 to a client that has it.
func (f File) Serve(req *web.Request) *web.Response {
	cache := "no-cache"
	if f.NamedByContent || f.Hash != "" && req.URL.Query().Get("id") == f.Hash {
		cache = "public, max-age=31536000, immutable"
	}

	return web.WrapHandler(compression.Handler(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// Weak, since the compressed body and the plain one are the same file.
		w.Header().Set("ETag", `W/"`+f.Hash+`"`)
		w.Header().Set("Cache-Control", cache)
		if f.Encoding != "" {
			// ServeContent leaves the length of an encoded body to the handler.
			w.Header().Set("Content-Encoding", f.Encoding)
			w.Header().Set("Content-Length", strconv.Itoa(len(f.Contents)))
		}
		http.ServeContent(w, r, f.Name, time.Time{}, bytes.NewReader(f.Contents))
	})))(req)
}
