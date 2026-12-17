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
// contract. Its bundle must pass halogen.RendererBundle.Check, the boot's check: its ID is a plain
// name, its assets hold app.js, app.css, fonts.css, Vite's manifest.json with an entry of app.js, a
// version.json of this module's schema.VersionNumber and every shared module's entry, Halogen's
// and its own. Beyond the boot, every shared module's entry must be an entry of the manifest,
// every page of schema.PageComponents an entry of the manifest under its Pages whose file is in the
// bundle, it must have each of the stubs that [halogen.RendererBundle] names, its stylesheet must be a file of its npm
// package, and a renderer that is also an asset module's target must name the bundle's ID:
//
//	func TestTheRendererConforms(t *testing.T) {
//		halogentest.AssertRendererConforms(t, myrenderer.New())
//	}
func AssertRendererConforms(t testing.TB, renderer halogen.Renderer) {
	t.Helper()
	if problems := rendererProblems(renderer); len(problems) > 0 {
		t.Fatalf("the renderer %s doesn't conform:\n- %s", renderer.Bundle().ID, strings.Join(problems, "\n- "))
	}
}

func rendererProblems(renderer halogen.Renderer) []string {
	built := renderer.Bundle()
	var problems []string
	if err := built.Check(); err != nil {
		problems = append(problems, strings.Split(err.Error(), "\n")...)
	}
	if target, ok := renderer.(halogen.ModuleTarget); ok && target.ID() != built.ID {
		problems = append(problems, fmt.Sprintf("its ID() is %q, but its bundle's ID is %q", target.ID(), built.ID))
	}
	var manifest bundle.Manifest
	if built.Assets != nil {
		if content, err := fs.ReadFile(built.Assets, "manifest.json"); err != nil || json.Unmarshal(content, &manifest) != nil {
			manifest = nil
		}
	}
	var entries []string
	for _, chunk := range manifest {
		if chunk.IsEntry {
			entries = append(entries, chunk.File)
		}
	}
	modules := slices.Clone(built.SharedModules)
	for _, module := range bundle.Modules {
		modules = append(modules, halogen.SharedModule(module))
	}
	for _, module := range modules {
		if manifest != nil && bundle.HasFile(built.Assets, module.Entry) && !slices.Contains(entries, module.Entry) {
			problems = append(problems, fmt.Sprintf("its manifest has no entry %s, of %s", module.Entry, module.Specifier))
		}
	}
	for _, page := range schema.PageComponents() {
		if manifest == nil {
			break
		}
		key, _ := bundle.PageEntry(built.Pages, built.Extension, string(page))
		chunk, ok := manifest[key]
		switch {
		case !ok:
			problems = append(problems, fmt.Sprintf("its manifest has no entry %s, of the page %s", key, page))
		case !bundle.HasFile(built.Assets, chunk.File):
			problems = append(problems, fmt.Sprintf("its bundle has no %s, the chunk of the page %s", chunk.File, page))
		}
	}
	for _, name := range bundle.Stubs {
		if _, ok := built.Stubs[name]; !ok {
			problems = append(problems, fmt.Sprintf("it has no %s stub", name))
		}
	}
	if file, ok := strings.CutPrefix(built.Stylesheet, built.Package+"/"); !ok || file == "" {
		problems = append(problems, fmt.Sprintf("its stylesheet %s isn't a file of its package %s", built.Stylesheet, built.Package))
	}

	return problems
}
