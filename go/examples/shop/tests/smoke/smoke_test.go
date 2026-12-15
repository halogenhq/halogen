// Package smoke runs Shop's smoke cases, conformance/http/smoke, against Go
// Shop with halogentest's HTTP case runner, each on Shop's seed in a database
// of its own, acting as the persona that the case names, the seeded member of
// the team who first took that Role.
package smoke

import (
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/models"
	"shop/tests"
)

// cases is the directory of the HTTP cases, read where it lives.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

func TestShopPassesItsSmokeCases(t *testing.T) {
	all := halogentest.ReadHTTPCases(t, cases)
	smoke := slices.DeleteFunc(all.Names(), func(name string) bool { return !strings.HasPrefix(name, "smoke/") })
	all.RunEach(t, smoke, nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, halogentest.ActAs) {
		client := tests.New(t, laraveltest.Env(env))
		return client, halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	})
}
