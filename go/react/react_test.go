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
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
)

type member struct{ ID int64 }

func (member) AuthIdentifier() string    { return "" }
func (member) AuthPassword() string      { return "" }
func (member) AuthRememberToken() string { return "" }

func TestTheRendererConforms(t *testing.T) {
	halogentest.AssertRendererConforms(t, react.New())
}

// The stubs are CI's copies of packages/react/stubs, which the generators of
// both implementations write from.
func TestTheStubsArePackagesReacts(t *testing.T) {
	stubs := react.New().Bundle().Stubs
	source := filepath.Join("..", "..", "packages", "react", "stubs")
	files, err := os.ReadDir(source)
	if err != nil {
		t.Fatal(err)
	}
	if len(files) != len(bundle.Stubs) || len(stubs) != len(bundle.Stubs) {
		t.Errorf("packages/react has %d stubs and the renderer %d, not one of each of %v", len(files), len(stubs), bundle.Stubs)
	}
	for _, name := range bundle.Stubs {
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

// A browser gets the scripts and the stylesheets as the build compressed them, and the route
// compresses the rest, the icons' small chunks included, as the browser suite's asset-delivery
// scenario checks.
func TestTheBundleArrivesCompressed(t *testing.T) {
	renderer := react.New()
	files := renderer.Bundle().Assets
	anvil, err := fs.Glob(files, "assets/anvil-*.js")
	if err != nil || len(anvil) != 1 {
		t.Fatalf("the bundle has %d chunks of the anvil's icon: %v", len(anvil), err)
	}
	content, err := fs.ReadFile(files, "manifest.json")
	if err != nil {
		t.Fatal(err)
	}
	var manifest map[string]struct {
		File    string   `json:"file"`
		Imports []string `json:"imports"`
	}
	if err := json.Unmarshal(content, &manifest); err != nil || len(manifest["src/app.tsx"].Imports) != 1 {
		t.Fatalf("the manifest's entry is %v, not one import of the shell: %v", manifest["src/app.tsx"], err)
	}
	shell := manifest[manifest["src/app.tsx"].Imports[0]].File
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer}})
	for _, test := range []struct{ file, accepts, want string }{
		{shell, "gzip, deflate, br, zstd", "br"},
		{"app.css", "gzip, deflate, br, zstd", "br"},
		{anvil[0], "gzip, deflate, br, zstd", "gzip"},
		{shell, "gzip", "gzip"},
		{"app.css", "br;q=0, gzip", "gzip"},
		{shell, "identity", ""},
	} {
		response := client.WithHeader("Accept-Encoding", test.accepts).Get("/vendor/" + react.Namespace + "/" + test.file)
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
		source := test.file
		body := []byte(response.Body)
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
		if want, _ := fs.ReadFile(files, source); !bytes.Equal(body, want) {
			t.Errorf("%s arrives as %d bytes, not the %d of %s", test.file, len(body), len(want), source)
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
	modules := slices.Clone(renderer.Bundle().SharedModules)
	for _, module := range bundle.Modules {
		modules = append(modules, halogen.SharedModule(module))
	}
	for _, module := range modules {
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
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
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
