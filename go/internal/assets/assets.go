// Package assets reads the asset modules that a panel loads beside its
// renderer's bundle: each module's version and chunks from the Vite manifest
// beside it, the namespace that serves an embedded one, and the import map
// and preloads that the root view loads them with.
package assets

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"html"
	"html/template"
	"io/fs"
	"path"
	"runtime"
	"strings"
	"sync"
	"weak"

	laravel "go.laravel.com"
	"go.laravel.com/vite"

	"halogenhq.dev/halogen/internal/bundle"
)

// ManifestFile is the manifest that Vite writes beside an asset module that
// it builds, with build.manifest: 'manifest.json'.
const ManifestFile = "manifest.json"

// Module is an asset module as its files make it.
type Module struct {
	// Version is a hash of the module's file and of its manifest.
	Version string
	// Hash is the content hash of the module's own file.
	Hash string
	// Chunks are the paths of the chunks that it loads, in the directory
	// that holds it, each once: those that its manifest's entry imports,
	// statically or with import(), and those import in turn.
	Chunks []string
	// Preloads are the paths of the chunks that it imports statically,
	// which load before it runs.
	Preloads []string
}

// Read reads the module at entry of files: one file, or with a Vite
// manifest beside it, the file and the chunks that the manifest's entry of
// it loads. It fails when the module's file can't be read, and, with what
// the manifest lacks, when the manifest isn't Vite's, has no entry whose
// file is the module's or no chunk of a key that the module loads, or names
// a chunk that files doesn't hold.
func Read(files fs.FS, entry string) (Module, error) {
	content, err := fs.ReadFile(files, entry)
	if err != nil {
		return Module{}, err
	}
	hash := bundle.ContentHash(content)
	directory, file := path.Split(entry)
	described, err := fs.ReadFile(files, directory+ManifestFile)
	if errors.Is(err, fs.ErrNotExist) {
		return Module{Version: hash, Hash: hash}, nil
	}
	if err != nil {
		return Module{}, err
	}
	var manifest bundle.Manifest
	if err := json.Unmarshal(described, &manifest); err != nil {
		return Module{}, fmt.Errorf("has a %s beside it that isn't a Vite manifest", ManifestFile)
	}
	for _, chunk := range manifest {
		if !chunk.IsEntry || chunk.File != file {
			continue
		}
		if key := manifest.Unresolved(chunk); key != "" {
			return Module{}, fmt.Errorf("has a %s beside it with no chunk %s, which the module loads", ManifestFile, key)
		}
		var chunks, preloads []string
		manifest.Imported(chunk, true, &chunks)
		manifest.Imported(chunk, false, &preloads)
		for i := range chunks {
			chunks[i] = directory + chunks[i]
			if !bundle.HasFile(files, chunks[i]) {
				return Module{}, fmt.Errorf("has a %s beside it that lists %s, which isn't there", ManifestFile, chunks[i])
			}
		}
		for i := range preloads {
			preloads[i] = directory + preloads[i]
		}

		return Module{
			Version:  bundle.ContentHash(append(content, described...)),
			Hash:     hash,
			Chunks:   chunks,
			Preloads: preloads,
		}, nil
	}

	return Module{}, fmt.Errorf("has a %s beside it with no entry whose file is %s", ManifestFile, file)
}

// Hashes returns the content hash of each of paths that read reads, as the
// page loads a module's stylesheets.
func Hashes(paths []string, read func(path string) []byte) []string {
	hashes := make([]string, 0, len(paths))
	for _, name := range paths {
		hashes = append(hashes, bundle.ContentHash(read(name)))
	}

	return hashes
}

// An application takes a namespace and a route once, and its panels may load one bundle, one theme and one module.
var served sync.Map

type servedName struct {
	app  weak.Pointer[laravel.Registrar]
	name string
}

func take(app *laravel.Registrar, name, owner string) (taker string, taken bool) {
	key := servedName{app: weak.Make(app), name: name}
	first, taken := served.LoadOrStore(key, owner)
	if !taken {
		runtime.AddCleanup(app, func(key servedName) { served.Delete(key) }, key)
	}

	return first.(string), taken
}

// Serve serves files, an embedded module's bundle, under namespace for
// owner, a plugin's ID or "" for the host, unless a module of the same owner
// serves it already in the application. Another owner's is left to
// Registrar.Assets, which refuses a namespace that is taken.
func Serve(app *laravel.Registrar, namespace, owner string, files fs.FS) {
	if taker, taken := take(app, namespace, owner); !taken || taker != owner {
		app.Assets(namespace, files)
	}
}

// ImportMap is the page's import map: each URL or bare specifier, in the
// order first added, and the URL that the browser loads for it.
type ImportMap struct {
	order   []string
	imports map[string]string
}

// Add resolves from to to, in place of what an earlier Add resolved it to.
func (m *ImportMap) Add(from, to string) {
	if m.imports == nil {
		m.imports = map[string]string{}
	}
	if _, ok := m.imports[from]; !ok {
		m.order = append(m.order, from)
	}
	m.imports[from] = to
}

// Head returns the import map's script and a module preload of each of
// preloads, with the request's nonce on ctx.
func (m *ImportMap) Head(ctx context.Context, preloads []string) template.HTML {
	var encoded strings.Builder
	encoded.WriteString(`{"imports":{`)
	for i, from := range m.order {
		if i > 0 {
			encoded.WriteByte(',')
		}
		key, _ := json.Marshal(from)
		value, _ := json.Marshal(m.imports[from])
		encoded.Write(key)
		encoded.WriteByte(':')
		encoded.Write(value)
	}
	encoded.WriteString(`}}`)
	nonce := ""
	if value := vite.CSPNonce(ctx); value != "" {
		nonce = ` nonce="` + html.EscapeString(value) + `"`
	}
	// A < would end the script early, and JSON reads < as <.
	head := `<script type="importmap" data-cfasync="false"` + nonce + `>` + strings.ReplaceAll(encoded.String(), "<", `<`) + `</script>`
	for _, url := range preloads {
		head += `<link rel="modulepreload" href="` + html.EscapeString(url) + `"` + nonce + `>`
	}

	return template.HTML(head) //nolint:gosec // The import map's JSON escapes <, and the attributes are escaped.
}
