// Package conformance runs the HTTP cases of conformance/http, which every
// language's Forge answers the same, against The Forge in Go with
// halogentest's runner: each case on The Forge's seed in a database of its
// own with the environment it names, acting as the persona that the case
// names, the seeded staff member who first took that Role. Shop runs the
// cases of smoke/. A case that known-missing.json lists is skipped with the
// phase that passes it, and fails the run once it passes.
package conformance

import (
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// cases is the directory of the HTTP cases, read where it lives.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

func TestTheForgeAnswersEveryCase(t *testing.T) {
	all := halogentest.ReadHTTPCases(t, cases)
	forge := slices.DeleteFunc(all.Names(), func(name string) bool { return strings.HasPrefix(name, "smoke/") })
	missing := halogentest.ReadKnownMissing(t, "known-missing.json")
	all.RunEach(t, forge, missing, func(t *testing.T, env map[string]string) (*laraveltest.Client, halogentest.ActAs) {
		client := tests.New(t, laraveltest.Env(env))
		return client, halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	})
}
