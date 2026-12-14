package halogentest

import (
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/schema"
)

// AssertRendererConforms fails the test with every way that renderer breaks the renderer
// contract: its ID must be a plain name, it must be built for this module's
// schema.VersionNumber, its bundle must hold app.js, app.css, fonts.css and a Vite manifest that
// parses, every shared module's entry, Halogen's and its own, must be a file of the bundle and an
// entry of the manifest, every page of schema.PageComponents must be an entry of the manifest under
// its Pages whose file is in the bundle, it must have a stub of each of halogen.StubNames, and its
// stylesheet must be a file of its npm package:
//
//	func TestTheRendererConforms(t *testing.T) {
//		halogentest.AssertRendererConforms(t, myrenderer.New())
//	}
func AssertRendererConforms(t testing.TB, renderer halogen.Renderer) {
	t.Helper()
	if problems := rendererProblems(renderer); len(problems) > 0 {
		t.Fatalf("the renderer %s doesn't conform:\n- %s", renderer.ID(), strings.Join(problems, "\n- "))
	}
}

// rendererProblems returns every way that renderer breaks the renderer contract.
func rendererProblems(renderer halogen.Renderer) []string {
	var problems []string
	if !bundle.IsPlainName(renderer.ID()) {
		problems = append(problems, fmt.Sprintf("its ID %q isn't a plain name, such as fixture", renderer.ID()))
	}
	if renderer.Schema() != schema.VersionNumber {
		problems = append(problems, fmt.Sprintf("it was built for schema version %d, but this Halogen's is version %d", renderer.Schema(), schema.VersionNumber))
	}
	assets := renderer.Assets()
	has := func(name string) bool {
		info, err := fs.Stat(assets, name)
		return err == nil && !info.IsDir()
	}
	for _, file := range bundle.Files {
		if !has(file) {
			problems = append(problems, fmt.Sprintf("its bundle has no %s", file))
		}
	}
	var manifest map[string]struct {
		File    string `json:"file"`
		IsEntry bool   `json:"isEntry"`
	}
	read := false
	if content, err := fs.ReadFile(assets, "manifest.json"); err == nil {
		if err := json.Unmarshal(content, &manifest); err != nil {
			problems = append(problems, "its manifest.json isn't a Vite manifest")
		} else {
			read = true
		}
	}
	var entries []string
	for _, chunk := range manifest {
		if chunk.IsEntry {
			entries = append(entries, chunk.File)
		}
	}
	for _, module := range slices.Concat(halogen.HalogenModules, renderer.SharedModules()) {
		switch {
		case !has(module.Entry):
			problems = append(problems, fmt.Sprintf("its bundle has no %s, the entry of %s", module.Entry, module.Specifier))
		case read && !slices.Contains(entries, module.Entry):
			problems = append(problems, fmt.Sprintf("its manifest has no entry %s, of %s", module.Entry, module.Specifier))
		}
	}
	for _, page := range schema.PageComponents() {
		if !read {
			break
		}
		key, _ := bundle.PageEntry(renderer, string(page))
		chunk, ok := manifest[key]
		switch {
		case !ok:
			problems = append(problems, fmt.Sprintf("its manifest has no entry %s, of the page %s", key, page))
		case !has(chunk.File):
			problems = append(problems, fmt.Sprintf("its bundle has no %s, the chunk of the page %s", chunk.File, page))
		}
	}
	stubs := renderer.Stubs()
	for _, name := range halogen.StubNames {
		if _, ok := stubs[name]; !ok {
			problems = append(problems, fmt.Sprintf("it has no %s stub", name))
		}
	}
	if file, ok := strings.CutPrefix(renderer.Stylesheet(), renderer.Package()+"/"); !ok || file == "" {
		problems = append(problems, fmt.Sprintf("its stylesheet %s isn't a file of its package %s", renderer.Stylesheet(), renderer.Package()))
	}

	return problems
}
