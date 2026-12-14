package assets

import (
	"slices"
	"strings"
	"testing"
	"testing/fstest"
)

// manifest is the Vite manifest of a module that imports a shared chunk statically and loads the Calendar and the
// map with import(), both of which import the shared chunk, and the map a chunk of its own.
const manifest = `{
  "resources/js/extensions.ts": { "file": "extensions.js", "name": "extensions", "src": "resources/js/extensions.ts", "isEntry": true, "imports": ["_shared-B1x2.js"], "dynamicImports": ["resources/js/halogen/calendar.ts", "resources/js/halogen/map.ts"] },
  "_shared-B1x2.js": { "file": "shared-B1x2.js", "name": "shared" },
  "_tiles-C3y4.js": { "file": "tiles-C3y4.js", "name": "tiles", "imports": ["_shared-B1x2.js"] },
  "resources/js/halogen/calendar.ts": { "file": "calendar-D5z6.js", "name": "calendar", "src": "resources/js/halogen/calendar.ts", "isDynamicEntry": true, "imports": ["_shared-B1x2.js"] },
  "resources/js/halogen/map.ts": { "file": "map-E7w8.js", "name": "map", "src": "resources/js/halogen/map.ts", "isDynamicEntry": true, "imports": ["_shared-B1x2.js"], "dynamicImports": ["_tiles-C3y4.js"] }
}`

// built returns the files of a module that Vite built into build/extensions with the manifest described, beside the
// chunks of manifest and the Calendar's chunk of a later build, and of a hand-written one in redirects.
func built(described, module string) fstest.MapFS {
	files := fstest.MapFS{
		"build/extensions/extensions.js": {Data: []byte(module)},
		"build/extensions/manifest.json": {Data: []byte(described)},
		"redirects/redirects.js":         {Data: []byte("import './redirects-notice.js';")},
	}
	for _, chunk := range []string{"shared-B1x2.js", "tiles-C3y4.js", "calendar-D5z6.js", "map-E7w8.js", "calendar-F9v0.js"} {
		files["build/extensions/"+chunk] = &fstest.MapFile{Data: []byte("export {};")}
	}

	return files
}

func TestAModulesManifestNamesEachChunkItLoadsOnceUnderItsDirectory(t *testing.T) {
	module, err := Read(built(manifest, "export {};"), "build/extensions/extensions.js")
	if err != nil {
		t.Fatal(err)
	}
	want := []string{"build/extensions/shared-B1x2.js", "build/extensions/calendar-D5z6.js", "build/extensions/map-E7w8.js", "build/extensions/tiles-C3y4.js"}
	if !slices.Equal(module.Chunks, want) {
		t.Errorf("the chunks are %v, not %v", module.Chunks, want)
	}
	if want := []string{"build/extensions/shared-B1x2.js"}; !slices.Equal(module.Preloads, want) {
		t.Errorf("the preloads are %v, not the static imports alone, %v", module.Preloads, want)
	}
}

func TestAModulesVersionFollowsItsFileAndItsManifest(t *testing.T) {
	version := func(described, module string) string {
		read, err := Read(built(described, module), "build/extensions/extensions.js")
		if err != nil {
			t.Fatal(err)
		}
		return read.Version
	}
	renamed := `{"resources/js/extensions.ts": { "file": "extensions.js", "isEntry": true, "dynamicImports": ["resources/js/halogen/calendar.ts"] }, "resources/js/halogen/calendar.ts": { "file": "calendar-F9v0.js", "isDynamicEntry": true }}`
	if version(manifest, "export {};") != version(manifest, "export {};") {
		t.Error("the version of the same files changes")
	}
	if version(manifest, "export {};") == version(manifest, "export { a };") {
		t.Error("a change to the module keeps its version")
	}
	if version(manifest, "export {};") == version(renamed, "export {};") {
		t.Error("a chunk's change, which renames it in the manifest, keeps the module's version")
	}
}

func TestAModuleWithoutAManifestIsOneFile(t *testing.T) {
	module, err := Read(built(manifest, ""), "redirects/redirects.js")
	if err != nil {
		t.Fatal(err)
	}
	if module.Version == "" || len(module.Chunks) > 0 || len(module.Preloads) > 0 {
		t.Errorf("the hand-written module reads as %+v", module)
	}
}

func TestAManifestWithoutTheModulesEntryFails(t *testing.T) {
	files := built(manifest, "")
	files["build/extensions/shared-B1x2.js"] = &fstest.MapFile{Data: []byte("export const label = 'Reports';")}
	_, err := Read(files, "build/extensions/shared-B1x2.js")
	if want := "has a manifest.json beside it with no entry whose file is shared-B1x2.js"; err == nil || err.Error() != want {
		t.Errorf("the module of no entry fails with %v, not %q", err, want)
	}
	_, err = Read(built("[]", ""), "build/extensions/extensions.js")
	if want := "has a manifest.json beside it that isn't a Vite manifest"; err == nil || err.Error() != want {
		t.Errorf("the module of an unreadable manifest fails with %v, not %q", err, want)
	}
}

func TestAnIncompleteBuildFails(t *testing.T) {
	files := built(manifest, "")
	delete(files, "build/extensions/tiles-C3y4.js")
	_, err := Read(files, "build/extensions/extensions.js")
	if want := "has a manifest.json beside it that lists build/extensions/tiles-C3y4.js, which isn't there"; err == nil || err.Error() != want {
		t.Errorf("the module of a missing chunk fails with %v, not %q", err, want)
	}
	unlisted := strings.Replace(manifest, `"_tiles-C3y4.js": { "file": "tiles-C3y4.js", "name": "tiles", "imports": ["_shared-B1x2.js"] },`, "", 1)
	_, err = Read(built(unlisted, ""), "build/extensions/extensions.js")
	if want := "has a manifest.json beside it with no chunk _tiles-C3y4.js, which the module loads"; err == nil || err.Error() != want {
		t.Errorf("the module of a chunk that its manifest lacks fails with %v, not %q", err, want)
	}
}
