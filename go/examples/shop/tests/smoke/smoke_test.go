// Package smoke runs Shop's smoke cases, conformance/http/smoke, against Go
// Shop with halogentest's HTTP case runner, each on Shop's seed in a database
// of its own, acting as the persona that the case names, the seeded member of
// the team of that Role: every case but those that known-missing.json lists,
// with the phase that will pass them.
package smoke

import (
	"context"
	"encoding/json/v2"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"shop/models"
	"shop/tests"
)

// cases is the directory of the HTTP cases, read where it lives.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

func TestShopPassesItsSmokeCases(t *testing.T) {
	all := halogentest.ReadHTTPCases(t, cases)
	smoke := slices.DeleteFunc(all.Names(), func(name string) bool { return !strings.HasPrefix(name, "smoke/") })
	missing := knownMissing(t)
	for name := range missing {
		if !slices.Contains(smoke, name) {
			t.Errorf("known-missing.json lists %s, which is no smoke case", name)
		}
	}
	for _, name := range smoke {
		t.Run(strings.TrimPrefix(name, "smoke/"), func(t *testing.T) {
			if phase, ok := missing[name]; ok {
				t.Skipf("Go Shop passes it from %s", phase)
			}
			client := tests.New(t)
			all.Case(t, name).Run(t, client.Client, func(browser *webtest.Client, persona string) *webtest.Client {
				user := member(t, client, persona)
				return browser.WithContext(func(ctx context.Context) context.Context {
					return auth.WithUser(ctx, &user)
				})
			})
		})
	}
}

// member returns the seeded member of the team who first took the persona's
// role.
func member(t *testing.T, client *laraveltest.Client, persona string) models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", persona).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatalf("no member of the team is %s: %v", persona, err)
	}

	return user
}

// knownMissing returns the cases that Go Shop doesn't pass yet, by name, with
// the phase that will pass each.
func knownMissing(t *testing.T) map[string]string {
	t.Helper()
	content, err := os.ReadFile("known-missing.json")
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Missing []struct {
			Case  string `json:"case"`
			Phase string `json:"phase"`
		} `json:"missing"`
	}
	if err := json.Unmarshal(content, &file); err != nil {
		t.Fatalf("known-missing.json: %v", err)
	}
	missing := map[string]string{}
	for _, entry := range file.Missing {
		if strings.TrimSpace(entry.Phase) == "" {
			t.Errorf("known-missing.json names no phase for %s", entry.Case)
		}
		missing[entry.Case] = entry.Phase
	}

	return missing
}
