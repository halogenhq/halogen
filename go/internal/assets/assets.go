// Package assets reads the asset modules that a panel loads beside its
// renderer's bundle: each module's graph of files with their hashes, its
// version, the namespace that serves an embedded one, and the import map and
// preloads that the root view loads them with.
package assets

import (
	"context"
	"encoding/json/v2"
	"html"
	"html/template"
	"io/fs"
	"runtime"
	"slices"
	"strings"
	"sync"
	"weak"

	"go.laravel.com"
	"go.laravel.com/vite"

	"halogenhq.dev/halogen/internal/bundle"
)

// File is a file that an asset module is made of: its path in the directory
// that holds the module, and its content hash.
type File struct {
	Path string
	Hash string
}

// Graph returns the files of the module at entry, a path that read reads,
// and of every file that it imports by a relative specifier and those
// import in turn, each once, the module's first. A file that it imports and
// read can't read is left out.
func Graph(entry string, read func(path string) ([]byte, bool)) []File {
	var files []File
	queue := []string{entry}
	for len(queue) > 0 {
		path := queue[0]
		queue = queue[1:]
		if slices.ContainsFunc(files, func(file File) bool { return file.Path == path }) {
			continue
		}
		content, ok := read(path)
		if !ok {
			continue
		}
		for _, specifier := range relativeImports(string(content)) {
			if resolved, ok := resolveImport(path, specifier); ok {
				queue = append(queue, resolved)
			}
		}
		files = append(files, File{Path: path, Hash: bundle.ContentHash(content)})
	}

	return files
}

// Version returns the hash of a module's files.
func Version(graph []File) string {
	hashes := make([]string, len(graph))
	for i, file := range graph {
		hashes[i] = file.Hash
	}

	return bundle.ContentHash([]byte(strings.Join(hashes, ",")))
}

// Hashes returns the content hash of each of paths that read reads, as the
// page loads a module's stylesheets.
func Hashes(paths []string, read func(path string) []byte) []string {
	hashes := make([]string, 0, len(paths))
	for _, path := range paths {
		hashes = append(hashes, bundle.ContentHash(read(path)))
	}

	return hashes
}

// relativeImports returns the relative specifiers, such as ./chunk.js, that
// the JavaScript code imports or exports from, or loads with import(): the
// string literals that start with ./ or ../ after from, import or import(,
// outside comments.
func relativeImports(code string) []string {
	var found []string
	for at := 0; at < len(code); {
		switch {
		case strings.HasPrefix(code[at:], "//"):
			end := strings.IndexByte(code[at:], '\n')
			if end < 0 {
				return found
			}
			at += end
		case strings.HasPrefix(code[at:], "/*"):
			end := strings.Index(code[at+2:], "*/")
			if end < 0 {
				return found
			}
			at += end + 4
		case code[at] == '\'' || code[at] == '"' || code[at] == '`':
			quote, end := code[at], at+1
			for end < len(code) && code[end] != quote {
				if code[end] == '\\' {
					end++
				}
				end++
			}
			literal := code[at+1 : min(end, len(code))]
			if (strings.HasPrefix(literal, "./") || strings.HasPrefix(literal, "../")) && !strings.Contains(literal, "${") && followsImport(code[:at]) {
				found = append(found, literal)
			}
			at = end + 1
		default:
			at++
		}
	}

	return found
}

// followsImport reports whether code ends with the keyword from or import,
// or with import(.
func followsImport(code string) bool {
	code = strings.TrimRight(code, " \t\r\n")
	if trimmed, ok := strings.CutSuffix(code, "("); ok {
		code = strings.TrimRight(trimmed, " \t\r\n")
	}
	for _, keyword := range []string{"from", "import"} {
		before, ok := strings.CutSuffix(code, keyword)
		if !ok {
			continue
		}
		if before == "" {
			return true
		}
		if last := rune(before[len(before)-1]); !bundle.IsWordRune(last) && last != '$' && last != '.' {
			return true
		}
	}

	return false
}

// resolveImport returns the path that the relative specifier names from the
// file at path, or false when it leaves the directory that holds the module.
func resolveImport(path, specifier string) (string, bool) {
	specifier, _, _ = strings.Cut(specifier, "?")
	specifier, _, _ = strings.Cut(specifier, "#")
	segments := strings.Split(path, "/")
	segments = segments[:len(segments)-1]
	for segment := range strings.SplitSeq(specifier, "/") {
		switch segment {
		case "", ".":
		case "..":
			if len(segments) == 0 {
				return "", false
			}
			segments = segments[:len(segments)-1]
		default:
			segments = append(segments, segment)
		}
	}

	return strings.Join(segments, "/"), true
}

// served holds, for each application, the namespaces that its panels serve
// embedded modules under, with the plugin whose module took each, or "" for
// the host's. Registrar.Assets takes a namespace once per application, and
// panels that load one bundle serve it once.
var served sync.Map

type servedNamespace struct {
	app       weak.Pointer[laravel.Registrar]
	namespace string
}

// Serve serves files, an embedded module's bundle, under namespace for
// owner, a plugin's ID or "" for the host, unless a module of the same owner
// serves it already in the application. Another owner's is left to
// Registrar.Assets, which refuses a namespace that is taken.
func Serve(app *laravel.Registrar, namespace, owner string, files fs.FS) {
	key := servedNamespace{app: weak.Make(app), namespace: namespace}
	taker, taken := served.LoadOrStore(key, owner)
	if !taken {
		runtime.AddCleanup(app, func(key servedNamespace) { served.Delete(key) }, key)
	}
	if !taken || taker != owner {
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
	head := `<script type="importmap"` + nonce + `>` + strings.ReplaceAll(encoded.String(), "<", `<`) + `</script>`
	for _, url := range preloads {
		head += `<link rel="modulepreload" href="` + html.EscapeString(url) + `"` + nonce + `>`
	}

	return template.HTML(head) //nolint:gosec // The import map's JSON escapes <, and the attributes are escaped.
}
