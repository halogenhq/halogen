package halogen_test

import (
	"maps"
	"strings"
	"testing"
	"testing/fstest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func TestTheFixtureRendererConforms(t *testing.T) {
	halogentest.AssertRendererConforms(t, halogentest.NewFixtureRenderer())
}

// fixtureBundle returns the fixture renderer's bundle with its assets changed by change.
func fixtureBundle(change func(assets fstest.MapFS)) halogen.RendererBundle {
	built := halogentest.NewFixtureRenderer().Bundle()
	assets := maps.Clone(built.Assets.(fstest.MapFS))
	change(assets)
	built.Assets = assets

	return built
}

func TestARendererBundleDeclaresItsSchemaVersion(t *testing.T) {
	if err := halogentest.NewFixtureRenderer().Bundle().Check(); err != nil {
		t.Fatalf("the fixture's bundle fails its check: %v", err)
	}
	for name, test := range map[string]struct {
		version []byte
		want    string
	}{
		"another version": {[]byte(`{"schema": 0}`), "the renderer fixture was built for schema version 0, but this Halogen's is version 1: update it to a release built for version 1"},
		"no version":      {[]byte(`{"schema": "1"}`), `the renderer fixture's version.json isn't {"schema": N}`},
		"no file":         {nil, "the renderer fixture's bundle has no version.json: build it"},
	} {
		built := fixtureBundle(func(assets fstest.MapFS) {
			if test.version == nil {
				delete(assets, "version.json")
				return
			}
			assets["version.json"] = &fstest.MapFile{Data: test.version}
		})
		if err := built.Check(); err == nil || !strings.Contains(err.Error(), test.want) {
			t.Errorf("%s: the check fails with %v, not %q", name, err, test.want)
		}
	}
}

func TestARendererBundleWithoutAssetsFails(t *testing.T) {
	built := halogentest.NewFixtureRenderer().Bundle()
	built.Assets = nil
	if err := built.Check(); err == nil || err.Error() != "the renderer fixture's bundle has no assets: build it, and embed the directory that holds it" {
		t.Errorf("the check fails with %v", err)
	}
}

func TestARendererBundleWithoutTheEntryInItsManifestFails(t *testing.T) {
	built := fixtureBundle(func(assets fstest.MapFS) {
		assets["manifest.json"] = &fstest.MapFile{Data: []byte(`{"src/fonts.css": {"file": "fonts.css", "isEntry": true}}`)}
	})
	if err := built.Check(); err == nil || !strings.Contains(err.Error(), "the renderer fixture: its manifest.json has no entry of app.js") {
		t.Errorf("the check fails with %v", err)
	}
}

// staleRenderer is a renderer of another schema version, whose bundle lacks
// files of the contract, under an ID that no vendor namespace takes.
type staleRenderer struct {
	id string
}

func (r staleRenderer) Bundle() halogen.RendererBundle {
	built := halogentest.NewFixtureRenderer().Bundle()
	built.ID = r.id
	built.Assets = fstest.MapFS{"app.js": {}, "version.json": {Data: []byte(`{"schema": 0}`)}}

	return built
}

func TestTheBootRefusesARendererThatCantDrawThePanel(t *testing.T) {
	err := halogen.NewPanel("admin", everyone()).Renderer(staleRenderer{"stale"}).Check()
	for _, want := range []string{
		"halogen: the admin panel: the renderer stale was built for schema version 0, but this Halogen's is version 1",
		"halogen: the admin panel: the renderer stale's bundle has no app.css, fonts.css, manifest.json, runtime/halogen-core.js, the entry of @halogenhq/core",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
	err = halogen.NewPanel("admin", everyone()).Renderer(staleRenderer{"../stale"}).Check()
	if want := `halogen: the admin panel: the renderer's ID "../stale" isn't a plain name`; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}
}
