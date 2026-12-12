package halogentest

import (
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
)

// AssertPanelBoots asserts that panel boots, with the checks that its
// Register runs: its resources' and pages' slugs, what each resource's
// declarations get wrong, such as a form field that isn't a column, its
// render hooks, its Content Security Policy, its plugins and its renderer's
// bundle. It fails t with the report of every problem, as the application's
// start fails with. halogen:install writes a test that runs it on the
// application's panel:
//
//	func TestThePanelBoots(t *testing.T) {
//		halogentest.AssertPanelBoots(t, admin.Panel())
//	}
func AssertPanelBoots[U auth.Authenticatable](t testing.TB, panel *halogen.Panel[U]) {
	t.Helper()
	if err := panel.Check(); err != nil {
		t.Errorf("the panel doesn't boot:\n%v", err)
	}
}
