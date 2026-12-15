package react_test

import (
	"bytes"
	"compress/gzip"
	"context"
	"encoding/json/v2"
	"io"
	"io/fs"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"

	"go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
)

// member is a user of the panel that the renderer draws, of whom these tests need none.
type member struct{ ID int64 }

func (member) AuthIdentifier() string    { return "" }
func (member) AuthPassword() string      { return "" }
func (member) AuthRememberToken() string { return "" }

func TestTheRendererConforms(t *testing.T) {
	halogentest.AssertRendererConforms(t, react.New())
}

// The stubs are CI's copies of packages/react/stubs, which the generators of
// both editions write from.
func TestTheStubsArePackagesReacts(t *testing.T) {
	stubs := react.New().Bundle().Stubs
	source := filepath.Join("..", "..", "packages", "react", "stubs")
	files, err := os.ReadDir(source)
	if err != nil {
		t.Fatal(err)
	}
	if len(files) != len(halogen.StubNames) || len(stubs) != len(halogen.StubNames) {
		t.Errorf("packages/react has %d stubs and the renderer %d, not one of each of %v", len(files), len(stubs), halogen.StubNames)
	}
	for _, name := range halogen.StubNames {
		matches, err := filepath.Glob(filepath.Join(source, name+".*stub"))
		if err != nil || len(matches) != 1 {
			t.Fatalf("packages/react has no %s stub: %v", name, err)
		}
		want, err := os.ReadFile(matches[0])
		if err != nil {
			t.Fatal(err)
		}
		if stubs[name] != string(want) {
			t.Errorf("the %s stub differs from %s", name, matches[0])
		}
	}
}

func TestTheBundleIsServedWithNoNode(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{react.New()}})
	for _, file := range []string{"app.js", "app.css", "fonts.css", "manifest.json", "version.json"} {
		response := client.Get("/vendor/" + react.Namespace + "/" + file)
		if response.Status != http.StatusOK {
			t.Fatalf("%s is %d", file, response.Status)
		}
		hash := strings.TrimSuffix(strings.TrimPrefix(response.Header.Get("ETag"), `W/"`), `"`)
		if hash == "" {
			t.Fatalf("%s has no content hash", file)
		}
		if cache := response.Header.Get("Cache-Control"); cache != "no-cache" {
			t.Errorf("%s without its ?id= is cached as %q, not revalidated", file, cache)
		}
		if again := client.WithHeader("If-None-Match", response.Header.Get("ETag")).Get("/vendor/" + react.Namespace + "/" + file); again.Status != http.StatusNotModified {
			t.Errorf("%s at its ETag is %d, not 304", file, again.Status)
		}
		versioned := client.Get("/vendor/" + react.Namespace + "/" + file + "?id=" + hash)
		if cache := versioned.Header.Get("Cache-Control"); !strings.Contains(cache, "immutable") {
			t.Errorf("%s at its ?id= is cached as %q, not for good", file, cache)
		}
	}
}

// The bundle declares the schema version that core built it for, which the
// boot reads.
func TestTheBundleDeclaresItsSchemaVersion(t *testing.T) {
	content, err := fs.ReadFile(react.New().Bundle().Assets, "version.json")
	if err != nil {
		t.Fatal(err)
	}
	var version struct {
		Schema int `json:"schema"`
	}
	if err := json.Unmarshal(content, &version); err != nil || version.Schema != schema.VersionNumber {
		t.Errorf("version.json is %s, not schema version %d", content, schema.VersionNumber)
	}
}

func TestTheRendererIsItsModulesTarget(t *testing.T) {
	if renderer := react.New(); renderer.ID() != renderer.Bundle().ID || react.Namespace != "halogen-"+react.ID {
		t.Errorf("the renderer's ID %s, its bundle's %s and its namespace %s disagree", renderer.ID(), renderer.Bundle().ID, react.Namespace)
	}
}

// Each file arrives gzipped to a browser that accepts it, the icons' small chunks included, as the
// browser suite's asset-delivery scenario checks.
func TestTheBundleArrivesCompressed(t *testing.T) {
	renderer := react.New()
	icons, err := fs.Glob(renderer.Bundle().Assets, "assets/icons/*.js")
	if err != nil || len(icons) == 0 {
		t.Fatalf("the bundle has no icons' chunks: %v", err)
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer}}).WithHeader("Accept-Encoding", "gzip, deflate, br, zstd")
	for _, file := range []string{"app.js", "app.css", icons[0]} {
		response := client.Get("/vendor/" + react.Namespace + "/" + file)
		if response.Status != http.StatusOK {
			t.Fatalf("%s is %d", file, response.Status)
		}
		if encoding := response.Header.Get("Content-Encoding"); encoding != "gzip" {
			t.Errorf("%s arrives with the encoding %q, not gzip", file, encoding)
		}
		if vary := response.Header.Values("Vary"); !slices.Contains(vary, "Accept-Encoding") {
			t.Errorf("%s varies by %q, not by Accept-Encoding", file, vary)
		}
		reader, err := gzip.NewReader(strings.NewReader(response.Body))
		if err != nil {
			t.Fatalf("%s isn't gzip: %v", file, err)
		}
		body, err := io.ReadAll(reader)
		if err != nil {
			t.Fatal(err)
		}
		if want, _ := fs.ReadFile(renderer.Bundle().Assets, file); !bytes.Equal(body, want) {
			t.Errorf("%s decompresses to %d bytes, not the bundle's %d", file, len(body), len(want))
		}
	}
	if response := client.Get("/vendor/" + react.Namespace + "/missing.js"); response.Status != http.StatusNotFound {
		t.Errorf("a file that the bundle doesn't hold is %d", response.Status)
	}
}

func TestEveryModuleOfTheImportMapIsAnEntryOfTheBundle(t *testing.T) {
	renderer := react.New()
	manifest, err := fs.ReadFile(renderer.Bundle().Assets, "manifest.json")
	if err != nil {
		t.Fatal(err)
	}
	var chunks bundle.Manifest
	if err := json.Unmarshal(manifest, &chunks); err != nil {
		t.Fatalf("manifest.json isn't a Vite manifest: %v", err)
	}
	var entries []string
	for _, chunk := range chunks {
		if chunk.IsEntry {
			entries = append(entries, chunk.File)
		}
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer}})
	for _, module := range slices.Concat(halogen.HalogenModules, renderer.Bundle().SharedModules) {
		if !slices.Contains(entries, module.Entry) {
			t.Errorf("the manifest has no entry %s, of %s", module.Entry, module.Specifier)
		}
		if response := client.Get("/vendor/" + react.Namespace + "/" + module.Entry); response.Status != http.StatusOK {
			t.Errorf("%s, the entry of %s, is %d", module.Entry, module.Specifier, response.Status)
		}
	}
}

func TestTheHashedChunksAreCachedForGoodWithNoID(t *testing.T) {
	renderer := react.New()
	chunks, err := fs.ReadDir(renderer.Bundle().Assets, "assets")
	if err != nil || len(chunks) == 0 {
		t.Fatalf("the bundle has no chunks: %v", err)
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer}})
	response := client.Get("/vendor/" + react.Namespace + "/assets/" + chunks[0].Name())
	if response.Status != http.StatusOK {
		t.Fatalf("the chunk %s is %d", chunks[0].Name(), response.Status)
	}
	if cache := response.Header.Get("Cache-Control"); cache != "public, max-age=31536000, immutable" {
		t.Errorf("the chunk %s is cached as %q, not for good", chunks[0].Name(), cache)
	}
	if cache := client.Get("/vendor/" + react.Namespace + "/assets/missing.js").Header.Get("Cache-Control"); strings.Contains(cache, "immutable") {
		t.Errorf("a chunk that the bundle doesn't hold is cached as %q", cache)
	}
}

func TestTheStylesheetIsAFileOfThePackage(t *testing.T) {
	renderer := react.New()
	if file, ok := strings.CutPrefix(renderer.Bundle().Stylesheet, renderer.Bundle().Package+"/"); !ok || file == "" {
		t.Errorf("the stylesheet %s isn't a file of %s", renderer.Bundle().Stylesheet, renderer.Bundle().Package)
	}
}

func TestThePanelPreloadsTheChunksThatTheEntryAndThePageImport(t *testing.T) {
	renderer := react.New()
	manifest, err := fs.ReadFile(renderer.Bundle().Assets, "manifest.json")
	if err != nil {
		t.Fatal(err)
	}
	var chunks bundle.Manifest
	if err := json.Unmarshal(manifest, &chunks); err != nil {
		t.Fatal(err)
	}
	var imports []string
	for _, chunk := range chunks {
		if chunk.IsEntry && chunk.File == "app.js" {
			imports = chunk.Imports
		}
	}
	if len(imports) == 0 {
		t.Fatal("the bundle's entry imports no chunk")
	}
	login := chunks["src/pages/Auth/Login.tsx"]
	if login.File == "" {
		t.Fatal("the bundle has no login page")
	}
	imports = append(imports, login.Imports...)

	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	body := client.Get("/admin/login").AssertOK().Body
	if !regexp.MustCompile(`<link rel="modulepreload" href="[^"]*/vendor/` + react.Namespace + `/` + regexp.QuoteMeta(login.File) + `"`).MatchString(body) {
		t.Errorf("the page doesn't preload its own chunk %s:\n%s", login.File, body)
	}
	for _, name := range imports {
		if chunks[name].IsEntry {
			continue
		}
		// The URL that the entry's import resolves to, with no ?id=, so the browser fetches the
		// chunk once.
		want := regexp.MustCompile(`<link rel="modulepreload" href="[^"]*/vendor/` + react.Namespace + `/` + regexp.QuoteMeta(chunks[name].File) + `"`)
		if !want.MatchString(body) {
			t.Errorf("the page doesn't preload %s:\n%s", chunks[name].File, body)
		}
	}
}
