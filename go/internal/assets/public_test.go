package assets

import (
	"compress/gzip"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/bundle"
)

type loading struct{ files []PublicFile }

func (l *loading) Register(app *laravel.Registrar) error {
	ServePublic(app, l.files)

	return nil
}

const forGood = "public, max-age=31536000, immutable"

// Two panels load the theme.
func publicClient(t *testing.T, debug bool) (client *laraveltest.Client, write func(name, content string)) {
	base := t.TempDir()
	write = func(name, content string) {
		file := filepath.Join(base, "public", name)
		if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(file, []byte(content), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	write("/build/theme.css", theme)
	write("/build/shared-B1x2.js", "export {};")
	files := []PublicFile{{URL: "/build/theme.css"}, {URL: "/build/shared-B1x2.js", NamedByContent: true}, {URL: "/build/missing.js"}}

	return laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{&loading{files}, &loading{files[:1]}},
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.App.BasePath, cfg.App.Debug = base, debug
		},
	}), write
}

var theme = strings.Repeat(".border{border-width:1px}", 200)

func TestAPublicFileArrivesCompressedAndStaysAtItsHash(t *testing.T) {
	client, _ := publicClient(t, false)
	hash := bundle.ContentHash([]byte(theme))
	for _, test := range []struct{ url, cache string }{
		{"/build/theme.css?id=" + hash, forGood},
		{"/build/theme.css?id=0000000000000000", "no-cache"},
		{"/build/theme.css", "no-cache"},
		{"/build/shared-B1x2.js", forGood},
	} {
		response := client.Get(test.url).AssertOK()
		if cache := response.Header.Get("Cache-Control"); cache != test.cache {
			t.Errorf("%s is cached as %q, not %q", test.url, cache, test.cache)
		}
	}

	response := client.WithHeader("Accept-Encoding", "gzip, deflate, br, zstd").Get("/build/theme.css").AssertOK().
		AssertHeader("Content-Encoding", "gzip").
		AssertHeader("Content-Type", "text/css; charset=utf-8").
		AssertHeader("Vary", "Accept-Encoding").
		AssertHeader("ETag", `W/"`+hash+`"`)
	reader, err := gzip.NewReader(strings.NewReader(response.Body))
	if err != nil {
		t.Fatal(err)
	}
	if body, err := io.ReadAll(reader); err != nil || string(body) != theme {
		t.Errorf("the theme reads back as %d bytes, not %d: %v", len(body), len(theme), err)
	}
	if len(response.Body)*10 > len(theme) {
		t.Errorf("the theme's %d bytes arrive as %d", len(theme), len(response.Body))
	}
	if plain := client.Get("/build/theme.css").AssertOK(); plain.Body != theme || plain.Header.Get("Content-Encoding") != "" {
		t.Errorf("a client that accepts no encoding gets %d bytes as %q", len(plain.Body), plain.Header.Get("Content-Encoding"))
	}
	client.WithHeader("If-None-Match", `W/"`+hash+`"`).Get("/build/theme.css").AssertStatus(http.StatusNotModified)
	client.Get("/build/missing.js").AssertStatus(http.StatusNotFound)
}

func TestARebuiltFileShowsInDebugModeAlone(t *testing.T) {
	for debug, want := range map[bool]string{true: "rebuilt", false: theme} {
		client, write := publicClient(t, debug)
		started := "/build/theme.css?id=" + bundle.ContentHash([]byte(theme))
		client.Get(started).AssertOK().AssertHeader("Cache-Control", forGood)
		write("/build/theme.css", "rebuilt")
		if url := CurrentURL(client.Context(), started); url != "/build/theme.css?id="+bundle.ContentHash([]byte(want)) {
			t.Errorf("with debug %t, a page loads the theme at %s after a build", debug, url)
		}
		if body := client.Get("/build/theme.css").AssertOK().Body; body != want {
			t.Errorf("with debug %t, a file that the first request read is %d bytes after a build, not %d", debug, len(body), len(want))
		}
	}
}
