// Package samplecases runs the cases of the docs' samples that need a
// database, conformance/http/samples, against Go Shop with halogentest's HTTP
// case runner, each on Shop's seed in a database of its own, acting as the
// persona that the case names, the seeded member of the team who first took
// that Role.
package samplecases

import (
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"
	"halogenhq.dev/halogen/halogentest/conformance"

	"shop/models"
	"shop/tests"
)

// Read where they live.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

func TestShopPassesItsSampleCases(t *testing.T) {
	all := conformance.ReadHTTPCases(t, cases)
	samples := slices.DeleteFunc(all.Names(), func(name string) bool { return !strings.HasPrefix(name, "samples/") })
	all.RunEach(t, samples, nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, conformance.ActAs) {
		client := tests.New(t, laraveltest.Env(env))
		return client, conformance.ActAsFirst[models.User](t, client.Context(), "role")
	})
}
