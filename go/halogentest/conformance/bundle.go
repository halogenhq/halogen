package conformance

import (
	"bytes"
	"compress/gzip"
	"context"
	"encoding/json/v2"
	"io"
	"io/fs"
	"net/http"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/schema"
)

type member struct{ ID int64 }

func (member) AuthIdentifier() string    { return "" }
func (member) AuthPassword() string      { return "" }
func (member) AuthRememberToken() string { return "" }

// AssertBundleServed checks how a panel serves the bundle of a renderer that Halogen ships: the
// caching of its files, their compression, and the chunks that a page preloads.
func AssertBundleServed(t *testing.T, renderer halogen.Renderer) {
	t.Helper()
	files := renderer.Bundle().Assets
	content, err := fs.ReadFile(files, "manifest.json")
	if err != nil {
		t.Fatal(err)
	}
	var chunks bundle.Manifest
	if err := json.Unmarshal(content, &chunks); err != nil {
		t.Fatal(err)
	}
	var entry bundle.Chunk
	for _, chunk := range chunks {
		if chunk.IsEntry && chunk.File == "app.js" {
			entry = chunk
		}
	}
	if len(entry.Imports) != 1 {
		t.Fatalf("app.js imports %v, not the shell alone", entry.Imports)
	}
	served := servedBundle{
		client: laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer}}),
		files:  files,
		path:   "/vendor/halogen-" + renderer.Bundle().ID + "/",
		chunks: chunks,
		shell:  chunks[entry.Imports[0]].File,
	}
	t.Run("a file is cached by its content", served.caches)
	t.Run("a hashed chunk is cached for good", served.cachesChunks)
	t.Run("a file arrives compressed", served.compresses)
	t.Run("a page preloads its chunks", func(t *testing.T) { served.preloads(t, renderer, entry) })
}

type servedBundle struct {
	client *laraveltest.Client
	files  fs.FS
	path   string
	chunks bundle.Manifest
	shell  string
}

func (s servedBundle) caches(t *testing.T) {
	for _, file := range bundle.Files {
		response := s.client.Get(s.path + file)
		if response.Status != http.StatusOK {
			t.Fatalf("%s is %d", file, response.Status)
		}
		tag := response.Header.Get("ETag")
		hash := strings.TrimSuffix(strings.TrimPrefix(tag, `W/"`), `"`)
		if hash == "" {
			t.Fatalf("%s has no content hash", file)
		}
		if cache := response.Header.Get("Cache-Control"); cache != "no-cache" {
			t.Errorf("%s without its ?id= is cached as %q, not revalidated", file, cache)
		}
		if again := s.client.WithHeader("If-None-Match", tag).Get(s.path + file); again.Status != http.StatusNotModified {
			t.Errorf("%s at its ETag is %d, not 304", file, again.Status)
		}
		if cache := s.client.Get(s.path + file + "?id=" + hash).Header.Get("Cache-Control"); !strings.Contains(cache, "immutable") {
			t.Errorf("%s at its ?id= is cached as %q, not for good", file, cache)
		}
	}
	if response := s.client.Get(s.path + "missing.js"); response.Status != http.StatusNotFound {
		t.Errorf("a file that the bundle doesn't hold is %d", response.Status)
	}
}

func (s servedBundle) cachesChunks(t *testing.T) {
	response := s.client.Get(s.path + s.shell)
	if response.Status != http.StatusOK {
		t.Fatalf("the chunk %s is %d", s.shell, response.Status)
	}
	if cache := response.Header.Get("Cache-Control"); cache != "public, max-age=31536000, immutable" {
		t.Errorf("the chunk %s is cached as %q, not for good", s.shell, cache)
	}
	if cache := s.client.Get(s.path + "assets/missing.js").Header.Get("Cache-Control"); cache != "no-store" {
		t.Errorf("a chunk that the bundle doesn't hold is cached as %q", cache)
	}
}

// The build compressed the scripts and the stylesheets, and the route compresses the rest, such as the entry, which
// only imports the shell.
func (s servedBundle) compresses(t *testing.T) {
	for _, test := range []struct{ file, accepts, want string }{
		{s.shell, "gzip, deflate, br, zstd", "br"},
		{"app.css", "gzip, deflate, br, zstd", "br"},
		{"app.js", "gzip, deflate, br, zstd", "gzip"},
		{s.shell, "gzip", "gzip"},
		{"app.css", "br;q=0, gzip", "gzip"},
		{s.shell, "identity", ""},
	} {
		response := s.client.WithHeader("Accept-Encoding", test.accepts).Get(s.path + test.file)
		if response.Status != http.StatusOK {
			t.Fatalf("%s is %d", test.file, response.Status)
		}
		if encoding := response.Header.Get("Content-Encoding"); encoding != test.want {
			t.Errorf("%s arrives with the encoding %q to a client that accepts %q, not %q", test.file, encoding, test.accepts, test.want)
			continue
		}
		if vary := response.Header.Values("Vary"); !slices.Equal(vary, []string{"Accept-Encoding"}) {
			t.Errorf("%s varies by %q, not by Accept-Encoding", test.file, vary)
		}
		source, body := test.file, []byte(response.Body)
		switch test.want {
		case "br":
			source += ".br"
			if length := response.Header.Get("Content-Length"); length != strconv.Itoa(len(body)) {
				t.Errorf("%s has the length %q, not %d", test.file, length, len(body))
			}
		case "gzip":
			reader, err := gzip.NewReader(strings.NewReader(response.Body))
			if err != nil {
				t.Fatalf("%s isn't gzip: %v", test.file, err)
			}
			if body, err = io.ReadAll(reader); err != nil {
				t.Fatal(err)
			}
		}
		if want, _ := fs.ReadFile(s.files, source); !bytes.Equal(body, want) {
			t.Errorf("%s arrives as %d bytes, not the %d of %s", test.file, len(body), len(want), source)
		}
	}
}

func (s servedBundle) preloads(t *testing.T, renderer halogen.Renderer, entry bundle.Chunk) {
	key, _ := bundle.PageEntry(renderer.Bundle().Pages, renderer.Bundle().Extension, string(schema.PageComponentAuthLogin))
	login := s.chunks[key]
	if login.File == "" {
		t.Fatal("the bundle has no login page")
	}
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	body := client.Get("/admin/login").AssertOK().Body
	files := []string{login.File}
	for _, name := range slices.Concat(entry.Imports, login.Imports) {
		if !s.chunks[name].IsEntry {
			files = append(files, s.chunks[name].File)
		}
	}
	for _, file := range files {
		// The URL that the entry's import resolves to, with no ?id=, so the browser fetches the chunk once.
		want := regexp.MustCompile(`<link rel="modulepreload" href="[^"]*` + regexp.QuoteMeta(s.path+file) + `"`)
		if !want.MatchString(body) {
			t.Errorf("the page doesn't preload %s:\n%s", file, body)
		}
	}
}
