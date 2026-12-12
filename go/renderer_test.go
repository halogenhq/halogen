package halogen_test

import (
	"io/fs"
	"strings"
	"testing"
	"testing/fstest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func TestTheFixtureRendererConforms(t *testing.T) {
	halogentest.AssertRendererConforms(t, halogentest.NewFixtureRenderer())
}

// staleRenderer is a renderer of another schema version, whose bundle lacks
// a file, under an ID that no vendor namespace takes.
type staleRenderer struct {
	*halogentest.FixtureRenderer
	id string
}

func (r staleRenderer) ID() string { return r.id }
func (staleRenderer) Schema() int  { return 0 }
func (staleRenderer) Assets() fs.FS {
	return fstest.MapFS{"app.js": {}}
}

func TestTheBootRefusesARendererThatCantDrawThePanel(t *testing.T) {
	err := halogen.NewPanel("admin", everyone()).Renderer(staleRenderer{halogentest.NewFixtureRenderer(), "stale"}).Check()
	for _, want := range []string{
		"the admin panel: the renderer stale (staleRenderer) was built for schema version 0, but this Halogen's is version 1",
		"the admin panel: the renderer stale (staleRenderer)'s bundle has no app.css, fonts.css, manifest.json, runtime/halogen-core.js, the entry of @halogenhq/core",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
	err = halogen.NewPanel("admin", everyone()).Renderer(staleRenderer{halogentest.NewFixtureRenderer(), "../stale"}).Check()
	if want := `the renderer staleRenderer's ID "../stale" isn't a plain name`; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}
}
