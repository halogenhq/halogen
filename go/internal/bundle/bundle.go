// Package bundle reads a renderer's built bundle as a panel serves it: the
// files that every bundle builds, its content hash, and Vite's manifest of
// its chunks, from which the root view preloads the first page and
// prefetches the others. Its Manifest is the one that the asset modules and
// the test kit read too.
package bundle

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"net/http"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Entry is the bundle's entry, which the root view loads.
const Entry = "app.js"

// VersionFile is the bundle's file that declares the schema version it
// renders, {"schema": 1}, which its build writes from @halogenhq/core's
// VERSION.
const VersionFile = "version.json"

// ThemeContract is the version of the theme contract, the design tokens and
// the data-halogen-* hooks that a theme restyles, that this Halogen's
// panels draw.
const ThemeContract = 2

// Files are the files that every renderer's bundle builds, by these names:
// the script that boots the panel, its stylesheet, the fonts' stylesheet,
// Vite's manifest of every chunk and the schema version.
var Files = []string{Entry, "app.css", "fonts.css", "manifest.json", VersionFile}

// Module is a bare specifier of the panel's import map and the entry of the
// bundle that it resolves to.
type Module struct {
	Specifier string
	Entry     string
}

// Modules are Halogen's own, which every renderer's bundle provides.
var Modules = []Module{
	{"@halogenhq/core", "runtime/halogen-core.js"},
	{"@halogenhq/core/registry", "runtime/halogen-core-registry.js"},
	{"@inertiajs/core", "runtime/inertia-core.js"},
	{"@tiptap/core", "runtime/tiptap-core.js"},
}

// Stubs are the names of the stubs that every renderer has, which the
// generators write from.
var Stubs = []string{
	"component.field",
	"component.column",
	"component.entry",
	"page.custom",
	"extensions.vite.config",
	"theme.css",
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

// Brotli returns the copy of the file name that the bundle's build compressed
// with Brotli, name + ".br" in files, for a request whose header accepts it,
// and false when the request doesn't or the bundle ships no copy.
func Brotli(files fs.FS, name string, header http.Header) ([]byte, bool) {
	if !Accepts(header, "br") {
		return nil, false
	}
	content, err := fs.ReadFile(files, name+".br")

	return content, err == nil
}

// Accepts reports whether a request whose header is header accepts the
// content coding coding, such as br, by its name. A weight of zero refuses
// it (RFC 9110, section 12.4.2).
func Accepts(header http.Header, coding string) bool {
	for accepted := range strings.SplitSeq(strings.Join(header.Values("Accept-Encoding"), ","), ",") {
		name, weight, weighted := strings.Cut(accepted, ";")
		if !strings.EqualFold(strings.TrimSpace(name), coding) {
			continue
		}
		if !weighted {
			return true
		}
		_, value, _ := strings.Cut(weight, "=")
		q, err := strconv.ParseFloat(strings.TrimSpace(value), 64)
		if err == nil && q > 0 {
			return true
		}
	}

	return false
}

// ContentHash returns the first 16 hex digits of content's SHA-256.
func ContentHash(content []byte) string {
	sum := sha256.Sum256(content)

	return hex.EncodeToString(sum[:])[:16]
}

// PageEntry returns the key of Vite's manifest of the page component of a
// renderer whose pages are in pages with the file extension extension, such
// as src/pages/Resources/Index.js for Halogen/Resources/Index, and false for
// a page outside Halogen's.
func PageEntry(pages, extension, component string) (string, bool) {
	name, ok := strings.CutPrefix(component, "Halogen/")
	if !ok {
		return "", false
	}

	return pages + "/" + name + "." + extension, true
}

// Chunk is a chunk of a Vite manifest, with what Vite's backend integration
// guide reads of it: its file, whether it is an entry, and the chunks that it
// imports, statically and with import().
type Chunk struct {
	File           string   `json:"file"`
	IsEntry        bool     `json:"isEntry"`
	Imports        []string `json:"imports"`
	DynamicImports []string `json:"dynamicImports"`
}

// Manifest is a Vite manifest, by the key of each chunk: an entry's source
// path, such as src/pages/Resources/Index.js, or _ and a shared chunk's file
// name.
type Manifest map[string]Chunk

// Imported appends the file of each chunk that chunk imports, directly or
// through another chunk, to files, each once: its static imports, and with
// dynamic, those it loads with import() too. An entry, the script's or a
// shared module's, loads at its versioned URL, so it isn't one of them.
func (m Manifest) Imported(chunk Chunk, dynamic bool, files *[]string) {
	imports := chunk.Imports
	if dynamic {
		imports = slices.Concat(chunk.Imports, chunk.DynamicImports)
	}
	for _, name := range imports {
		imported, ok := m[name]
		if !ok || imported.IsEntry || slices.Contains(*files, imported.File) {
			continue
		}
		*files = append(*files, imported.File)
		m.Imported(imported, dynamic, files)
	}
}

// Unresolved returns the first key that chunk imports, statically or with
// import(), directly or through a chunk that Imported follows, and that m
// has no chunk of, or "" when m has each.
func (m Manifest) Unresolved(chunk Chunk) string {
	seen := map[string]bool{}
	pending := []Chunk{chunk}
	for len(pending) > 0 {
		next := pending[0]
		pending = pending[1:]
		for _, name := range slices.Concat(next.Imports, next.DynamicImports) {
			if seen[name] {
				continue
			}
			seen[name] = true
			imported, ok := m[name]
			if !ok {
				return name
			}
			if !imported.IsEntry {
				pending = append(pending, imported)
			}
		}
	}

	return ""
}

// Bundle is a renderer's bundle as the panel reads it once, when it
// registers: its content hash and its Vite manifest, by each chunk's key.
type Bundle struct {
	pages, extension string
	hash             string
	manifest         Manifest
	entry            Chunk
}

// Read reads the bundle assets of a renderer whose pages are in pages with
// the file extension extension: the hash of its files, and its manifest
// with the entry that boots the panel.
func Read(assets fs.FS, pages, extension string) (*Bundle, error) {
	hash := sha256.New()
	for _, name := range Files {
		content, err := fs.ReadFile(assets, name)
		if err != nil {
			return nil, fmt.Errorf("its bundle has no %s: %w", name, err)
		}
		hash.Write(content)
	}
	content, err := fs.ReadFile(assets, "manifest.json")
	if err != nil {
		return nil, fmt.Errorf("its bundle has no manifest.json: %w", err)
	}
	read := &Bundle{pages: pages, extension: extension, hash: hex.EncodeToString(hash.Sum(nil))[:16]}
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
	b.manifest.Imported(b.entry, false, &files)
	if component != string(schema.PageComponentError) {
		b.page(component, &files)
	}

	return files
}

// Prefetches returns the files of the bundle that a visit to another of the
// panel's pages loads beyond those that Preloads returns for component, each
// once, for the browser to fetch once it is idle. A visit opens none of the
// pages of a guest, of an OAuth client or of a failure, so it has none of
// theirs. The screens' pages load on intent, as the assistant does, so no
// other page fetches their code.
func (b *Bundle) Prefetches(component string) []string {
	files := b.Preloads(component)
	preloaded := len(files)
	for _, other := range schema.PageComponents() {
		name := string(other)
		if other == schema.PageComponentError || strings.HasPrefix(name, "Halogen/Auth/") ||
			strings.HasPrefix(name, "Halogen/OAuth/") || strings.HasPrefix(name, "Halogen/Screens/") {
			continue
		}
		b.page(name, &files)
	}

	return files[preloaded:]
}

// page appends the chunk of the page component and the chunks it imports to
// files, each once.
func (b *Bundle) page(component string, files *[]string) {
	key, ok := PageEntry(b.pages, b.extension, component)
	if !ok {
		return
	}
	page, ok := b.manifest[key]
	if !ok || slices.Contains(*files, page.File) {
		return
	}
	*files = append(*files, page.File)
	b.manifest.Imported(page, false, files)
}
