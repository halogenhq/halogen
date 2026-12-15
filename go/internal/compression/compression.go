// Package compression compresses what a panel answers: its documents and
// JSON, and the files of its renderer's bundle and of the host's public
// directory that no build compressed.
package compression

import (
	"net/http"
	"slices"
	"strings"
	"sync"

	"github.com/klauspost/compress/gzhttp"
)

// Handler compresses next's responses with gzip for a client that accepts
// it, from 32 bytes, and names Accept-Encoding in their Vary. It leaves alone
// a response that has an encoding, and those that Compresses refuses.
func Handler(next http.Handler) http.Handler {
	return wrapper()(next)
}

var wrapper = sync.OnceValue(func() func(http.Handler) http.HandlerFunc {
	wrap, err := gzhttp.NewWrapper(
		gzhttp.EnableZstd(false),
		gzhttp.MinSize(32),
		gzhttp.ContentTypeFilter(Compresses),
	)
	if err != nil {
		panic(err)
	}

	return wrap
})

// Images and fonts are compressed already, and compression would hold back
// the lines of a stream.
var refused = []string{"image/", "font/", "text/csv", "text/event-stream", "application/grpc"}

// Compresses reports whether a response of contentType is worth compressing:
// text is, while an image, a font, an archive, a CSV download and an event
// stream aren't.
func Compresses(contentType string) bool {
	if strings.HasPrefix(contentType, "image/svg+xml") {
		return true
	}

	return gzhttp.DefaultContentTypeFilter(contentType) &&
		!slices.ContainsFunc(refused, func(prefix string) bool { return strings.HasPrefix(contentType, prefix) })
}
