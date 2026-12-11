package halogen

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"slices"
)

// Renderer draws a panel's pages in the browser from the schema and props
// that the panel sends: a bundle that a renderer's package embeds and
// constructs a Renderer around. The application lists the
// renderer in laravel.Options.Packages, which serves its bundle at
// /vendor/halogen-<id>/, and the panel's pages load it from there.
type Renderer interface {
	// ID names the renderer, a plain name such as "fixture", and its bundle's
	// vendor namespace, halogen-fixture.
	ID() string
	// Assets returns the built bundle: app.js, app.css, fonts.css and Vite's
	// manifest.json, beside the chunks they load.
	Assets() fs.FS
}

// bundleFiles are the files of a renderer's bundle that a page loads, whose
// content says which build of the bundle it is.
var bundleFiles = []string{"app.js", "app.css", "fonts.css", "manifest.json"}

// entryFile is the bundle's entry, which the root view loads.
const entryFile = "app.js"

// vendorNamespace returns the namespace that the application serves the
// renderer's bundle under.
func vendorNamespace(renderer Renderer) string {
	return "halogen-" + renderer.ID()
}

// bundleVersion returns the content hash of the renderer's bundle, the
// panel's Inertia asset version: a deploy that changes the bundle reloads
// the pages that browsers have open.
func bundleVersion(renderer Renderer) (string, error) {
	hash := sha256.New()
	for _, name := range bundleFiles {
		content, err := fs.ReadFile(renderer.Assets(), name)
		if err != nil {
			return "", fmt.Errorf("its bundle has no %s: %w", name, err)
		}
		hash.Write(content)
	}

	return hex.EncodeToString(hash.Sum(nil))[:16], nil
}

// contentHash returns the first 16 hex digits of content's SHA-256.
func contentHash(content []byte) string {
	sum := sha256.Sum256(content)

	return hex.EncodeToString(sum[:])[:16]
}

// manifestChunk is a chunk of Vite's build manifest, as its backend
// integration guide reads it.
type manifestChunk struct {
	File    string   `json:"file"`
	IsEntry bool     `json:"isEntry"`
	Imports []string `json:"imports"`
}

// entryImports returns the files of the chunks that the bundle's entry
// imports, directly or through another chunk, in the order Vite's backend
// integration guide preloads them: the page links each one as a
// modulepreload, so that the browser fetches them beside the entry rather
// than after it.
func entryImports(renderer Renderer) ([]string, error) {
	content, err := fs.ReadFile(renderer.Assets(), "manifest.json")
	if err != nil {
		return nil, fmt.Errorf("its bundle has no manifest.json: %w", err)
	}
	var manifest map[string]manifestChunk
	if err := json.Unmarshal(content, &manifest); err != nil {
		return nil, fmt.Errorf("its manifest.json: %w", err)
	}
	var imports []string
	var walk func(chunk manifestChunk)
	walk = func(chunk manifestChunk) {
		for _, name := range chunk.Imports {
			imported, ok := manifest[name]
			if !ok || slices.Contains(imports, imported.File) {
				continue
			}
			imports = append(imports, imported.File)
			walk(imported)
		}
	}
	for _, chunk := range manifest {
		if chunk.IsEntry && chunk.File == entryFile {
			walk(chunk)
			return imports, nil
		}
	}

	return nil, fmt.Errorf("its manifest.json has no entry of %s", entryFile)
}
