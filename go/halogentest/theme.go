package halogentest

import (
	"io/fs"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/stylesheet"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/internal/themecheck"
)

// AssertThemeConforms fails the test with every way that theme breaks the version of the theme
// contract that it targets, over renderer's stylesheet. It loads only its own files, with no other
// origin. It sets only the version's design tokens, and its rules select only the root, .dark and
// the version's frozen data-halogen-* hooks. Its tokens, with its Colors, keep the contrast rules of
// @halogenhq/core's css/contrast.json in light and dark mode and in every density: 4.5:1 for text,
// and 3:1 for boundaries, focus rings and chart marks. It reads the rules outside media queries:
//
//	func TestTheThemeConforms(t *testing.T) {
//		halogentest.AssertThemeConforms(t, softtheme.New(), react.New())
//	}
func AssertThemeConforms(t testing.TB, theme *halogen.Theme, renderer halogen.Renderer) {
	t.Helper()
	built := renderer.Bundle()
	if built.Assets == nil {
		t.Fatalf("the renderer %s has no assets", built.ID)
	}
	css, err := fs.ReadFile(built.Assets, "app.css")
	if err != nil {
		t.Fatalf("the renderer %s has no app.css: %v", built.ID, err)
	}
	read := testhook.ThemeOf(theme)
	if problems := themecheck.Problems(read, stylesheet.Parse("app.css", string(css))); len(problems) > 0 {
		t.Fatalf("the theme %s doesn't conform:\n- %s", read.ID, strings.Join(problems, "\n- "))
	}
}
