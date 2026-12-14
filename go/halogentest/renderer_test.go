package halogentest

import (
	"slices"
	"testing"

	"halogenhq.dev/halogen"
)

// misnamed is the fixture renderer under another ID than its bundle's, as an asset module's target.
type misnamed struct {
	*FixtureRenderer
}

func (misnamed) ID() string {
	return "other"
}

// misplaced is the fixture renderer, whose pages are elsewhere than its manifest keys them, with no stubs.
type misplaced struct {
	*FixtureRenderer
}

func (r misplaced) Bundle() halogen.RendererBundle {
	built := r.FixtureRenderer.Bundle()
	built.Pages, built.Stubs = "src/views", nil

	return built
}

func TestTheKitChecksMoreThanTheBoot(t *testing.T) {
	if problems := rendererProblems(NewFixtureRenderer()); len(problems) > 0 {
		t.Fatalf("the fixture doesn't conform: %v", problems)
	}
	problems := rendererProblems(misnamed{NewFixtureRenderer()})
	if want := `its ID() is "other", but its bundle's ID is "fixture"`; !slices.Contains(problems, want) {
		t.Errorf("the kit's problems %v don't have %q", problems, want)
	}
	problems = rendererProblems(misplaced{NewFixtureRenderer()})
	for _, want := range []string{
		"its manifest has no entry src/views/Resources/Index.js, of the page Halogen/Resources/Index",
		"it has no component.field stub",
		"it has no theme.css stub",
	} {
		if !slices.Contains(problems, want) {
			t.Errorf("the kit's problems %v don't have %q", problems, want)
		}
	}
}
