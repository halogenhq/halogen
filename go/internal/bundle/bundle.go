// Package bundle reads a renderer's built bundle as a panel serves it: the
// files that every bundle builds, its content hash, and Vite's manifest of
// its chunks, from which the root view preloads the first page.
package bundle

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"slices"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Entry is the bundle's entry, which the root view loads.
const Entry = "app.js"

// Files are the files that every renderer's bundle builds, by these names:
// the script that boots the panel, its stylesheet, the fonts' stylesheet and
// Vite's manifest of every chunk.
var Files = []string{Entry, "app.css", "fonts.css", "manifest.json"}

// Source is a renderer as its bundle is read: the bundle's files, and where
// its manifest keys the pages' sources, such as a halogen.Renderer.
type Source interface {
	Assets() fs.FS
	Pages() string
	Extension() string
}

// IsPlainName reports whether name is a plain name, such as redirects, which
// a renderer's ID and an asset module's namespace must be: letters, digits,
// dashes and underscores, which Laravel's vendor namespaces take.
func IsPlainName(name string) bool {
	return name != "" && !strings.ContainsFunc(name, func(r rune) bool { return !IsWordRune(r) && r != '-' })
}

// IsWordRune reports whether r is an ASCII letter, a digit or an
// underscore.
func IsWordRune(r rune) bool {
	return r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r >= '0' && r <= '9' || r == '_'
}

// HasFile reports whether files holds a file at name.
func HasFile(files fs.FS, name string) bool {
	info, err := fs.Stat(files, name)

	return err == nil && !info.IsDir()
}

// ContentHash returns the first 16 hex digits of content's SHA-256.
func ContentHash(content []byte) string {
	sum := sha256.Sum256(content)

	return hex.EncodeToString(sum[:])[:16]
}

// PageEntry returns the key of Vite's manifest of the page component of
// renderer, such as src/pages/Resources/Index.js for Halogen/Resources/Index,
// and false for a page outside Halogen's.
func PageEntry(renderer Source, component string) (string, bool) {
	name, ok := strings.CutPrefix(component, "Halogen/")
	if !ok {
		return "", false
	}

	return renderer.Pages() + "/" + name + "." + renderer.Extension(), true
}

// chunk is a chunk of Vite's build manifest, with what Vite's backend
// integration guide reads of it to preload a page.
type chunk struct {
	File    string   `json:"file"`
	IsEntry bool     `json:"isEntry"`
	Imports []string `json:"imports"`
}

// Bundle is a renderer's bundle as the panel reads it once, when it
// registers: its content hash and its Vite manifest, by each chunk's key.
type Bundle struct {
	renderer Source
	hash     string
	manifest map[string]chunk
	entry    chunk
}

// Read reads renderer's bundle: the hash of its files, and its manifest with
// the entry that boots the panel.
func Read(renderer Source) (*Bundle, error) {
	hash := sha256.New()
	for _, name := range Files {
		content, err := fs.ReadFile(renderer.Assets(), name)
		if err != nil {
			return nil, fmt.Errorf("its bundle has no %s: %w", name, err)
		}
		hash.Write(content)
	}
	content, err := fs.ReadFile(renderer.Assets(), "manifest.json")
	if err != nil {
		return nil, fmt.Errorf("its bundle has no manifest.json: %w", err)
	}
	read := &Bundle{renderer: renderer, hash: hex.EncodeToString(hash.Sum(nil))[:16]}
	if err := json.Unmarshal(content, &read.manifest); err != nil {
		return nil, fmt.Errorf("its manifest.json isn't a Vite manifest: %w", err)
	}
	for _, chunk := range read.manifest {
		if chunk.IsEntry && chunk.File == Entry {
			read.entry = chunk
			return read, nil
		}
	}

	return nil, fmt.Errorf("its manifest.json has no entry of %s", Entry)
}

// Hash returns the hash of the bundle's files.
func (b *Bundle) Hash() string {
	return b.hash
}

// Preloads returns the files of the bundle that the first page of component
// loads before it paints, in the order that Vite's backend integration guide
// preloads them: the chunks that the entry imports, then for one of
// Halogen's pages, the page's chunk and the chunks it imports, each once. The
// error page adds none, since its layout depends on whether the panel admits
// the user, and neither does a host's page, whose chunks its own build holds.
func (b *Bundle) Preloads(component string) []string {
	var files []string
	b.imported(b.entry, &files)
	if component == string(schema.PageComponentError) {
		return files
	}
	key, ok := PageEntry(b.renderer, component)
	if !ok {
		return files
	}
	page, ok := b.manifest[key]
	if !ok || slices.Contains(files, page.File) {
		return files
	}
	files = append(files, page.File)
	b.imported(page, &files)

	return files
}

// imported adds the file of each chunk that chunk imports, directly or
// through another chunk, to files, each once. A chunk that it imports
// dynamically loads later, and an entry, the script's or a shared module's,
// loads at its versioned URL; neither is one of them.
func (b *Bundle) imported(chunk chunk, files *[]string) {
	for _, name := range chunk.Imports {
		imported, ok := b.manifest[name]
		if !ok || imported.IsEntry || slices.Contains(*files, imported.File) {
			continue
		}
		*files = append(*files, imported.File)
		b.imported(imported, files)
	}
}
