package compression

import (
	"compress/gzip"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

func TestTextIsCompressedAndMediaStreamsAndDownloadsAreNot(t *testing.T) {
	for contentType, want := range map[string]bool{
		"text/html; charset=utf-8":  true,
		"application/json":          true,
		"text/css; charset=utf-8":   true,
		"text/javascript":           true,
		"image/svg+xml":             true,
		"application/manifest+json": true,
		"image/png":                 false,
		"image/webp":                false,
		"font/woff2":                false,
		"video/mp4":                 false,
		"application/zip":           false,
		"text/csv; charset=utf-8":   false,
		"text/event-stream":         false,
		"application/grpc":          false,
	} {
		if got := Compresses(contentType); got != want {
			t.Errorf("%s compresses: %t, not %t", contentType, got, want)
		}
	}
}

func TestAResponseFrom32BytesArrivesAsGzipToAClientThatAcceptsIt(t *testing.T) {
	long := strings.Repeat("a", 32)
	for _, test := range []struct{ body, accepts, encoding, want string }{
		{long, "gzip, deflate, br, zstd", "", "gzip"},
		{long, "br, zstd", "", ""},
		{long, "gzip;q=0", "", ""},
		{long, "", "", ""},
		{long[:31], "gzip", "", ""},
		{long, "gzip, br", "br", "br"},
	} {
		request := httptest.NewRequest(http.MethodGet, "/", nil)
		request.Header.Set("Accept-Encoding", test.accepts)
		recorded := httptest.NewRecorder()
		Handler(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
			w.Header().Set("Content-Type", "text/plain")
			if test.encoding != "" {
				w.Header().Set("Content-Encoding", test.encoding)
			}
			_, _ = io.WriteString(w, test.body)
		})).ServeHTTP(recorded, request)
		response := recorded.Result()
		if encoding := response.Header.Get("Content-Encoding"); encoding != test.want {
			t.Errorf("%d bytes arrive as %q to a client that accepts %q, not %q", len(test.body), encoding, test.accepts, test.want)
			continue
		}
		if vary := response.Header.Get("Vary"); vary != "Accept-Encoding" {
			t.Errorf("the response varies by %q, not by Accept-Encoding", vary)
		}
		body := io.Reader(response.Body)
		if test.want == "gzip" {
			reader, err := gzip.NewReader(response.Body)
			if err != nil {
				t.Fatal(err)
			}
			body = reader
		}
		if got, err := io.ReadAll(body); err != nil || string(got) != test.body {
			t.Errorf("the body reads back as %q: %v", got, err)
		}
	}
}
