// Package conformance runs the HTTP cases of conformance/http, which every
// language's Forge answers the same, against The Forge in Go with
// halogentest's runner: each case on The Forge's seed in a database of its
// own with the environment it names, acting as the persona that the case
// names, the seeded staff member who first took that Role. Shop runs the
// cases of home/, smoke/ and samples/. A case that known-missing.json lists is
// skipped with the phase that passes it, and fails the run once it passes.
package conformance

import (
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"
	"halogenhq.dev/halogen/halogentest/conformance"

	"demo/models"
	"demo/tests"
)

// Read where they live.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

func TestTheForgeAnswersEveryCase(t *testing.T) {
	all := conformance.ReadHTTPCases(t, cases)
	forge := slices.DeleteFunc(all.Names(), func(name string) bool {
		area, _, _ := strings.Cut(name, "/")
		return slices.Contains([]string{"home", "releases", "smoke", "samples"}, area)
	})
	missing := conformance.ReadKnownMissing(t, "known-missing.json")
	all.RunEach(t, forge, missing, func(t *testing.T, env map[string]string) (*laraveltest.Client, conformance.ActAs) {
		client := tests.New(t, laraveltest.Env(env))
		return client, conformance.ActAsFirst[models.User](t, client.Context(), "role")
	})
}
