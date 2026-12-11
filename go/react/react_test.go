package react_test

import (
	"encoding/json/v2"
	"io/fs"
	"net/http"
	"slices"
	"strings"
	"testing"

	"go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/react"
)

func TestTheBundleIsServedWithNoNode(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{react.New()}})
	for _, file := range []string{"app.js", "app.css", "fonts.css", "manifest.json"} {
		response := client.Get("/vendor/" + react.Namespace + "/" + file)
		if response.Status != http.StatusOK {
			t.Fatalf("%s is %d", file, response.Status)
		}
		hash := strings.Trim(response.Header.Get("ETag"), `"`)
		if hash == "" {
			t.Fatalf("%s has no content hash", file)
		}
		versioned := client.Get("/vendor/" + react.Namespace + "/" + file + "?id=" + hash)
		if cache := versioned.Header.Get("Cache-Control"); !strings.Contains(cache, "immutable") {
			t.Errorf("%s at its ?id= is cached as %q, not for good", file, cache)
		}
	}
}

func TestEveryModuleOfTheImportMapIsAnEntryOfTheBundle(t *testing.T) {
	renderer := react.New()
	manifest, err := fs.ReadFile(renderer.Assets(), "manifest.json")
	if err != nil {
		t.Fatal(err)
	}
	var chunks map[string]struct {
		File    string `json:"file"`
		IsEntry bool   `json:"isEntry"`
	}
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
	for _, module := range slices.Concat(react.HalogenModules, renderer.SharedModules()) {
		if !slices.Contains(entries, module.Entry) {
			t.Errorf("the manifest has no entry %s, of %s", module.Entry, module.Specifier)
		}
		if response := client.Get("/vendor/" + react.Namespace + "/" + module.Entry); response.Status != http.StatusOK {
			t.Errorf("%s, the entry of %s, is %d", module.Entry, module.Specifier, response.Status)
		}
	}
}

func TestTheStylesheetIsAFileOfThePackage(t *testing.T) {
	renderer := react.New()
	if file, ok := strings.CutPrefix(renderer.Stylesheet(), renderer.Package()+"/"); !ok || file == "" {
		t.Errorf("the stylesheet %s isn't a file of %s", renderer.Stylesheet(), renderer.Package())
	}
}
