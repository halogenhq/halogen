// Package conformance runs the HTTP cases of conformance/http, which every
// language's Forge answers the same, against The Forge in Go with
// halogentest's runner: each case on The Forge's seed in a database of its
// own, acting as the persona that the case names, the seeded staff member who
// first took that Role. Shop runs the cases of smoke/. A case that
// known-missing.json lists is skipped with the phase that passes it, and
// fails the run once it passes.
package conformance

import (
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// cases is the directory of the HTTP cases, read where it lives.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

// reverb is The Forge's broadcasting through Reverb, which the realtime
// cases subscribe to the channels of.
var reverb = map[string]string{
	"BROADCAST_CONNECTION": "reverb",
	"REVERB_APP_ID":        "forge",
	"REVERB_APP_KEY":       "forge-key",
	"REVERB_APP_SECRET":    "forge-secret",
	"REVERB_HOST":          "ws.theforge.test",
	"REVERB_PORT":          "443",
	"REVERB_SCHEME":        "https",
}

func TestTheForgeAnswersEveryCase(t *testing.T) {
	all := halogentest.ReadHTTPCases(t, cases)
	forge := slices.DeleteFunc(all.Names(), func(name string) bool { return strings.HasPrefix(name, "smoke/") })
	missing := halogentest.ReadKnownMissing(t, "known-missing.json")
	all.RunEach(t, forge, missing, func(t *testing.T) (*laraveltest.Client, halogentest.ActAs) {
		var with []laraveltest.Option
		if strings.Contains(t.Name(), "/realtime/") {
			with = append(with, laraveltest.Env(reverb))
		}
		client := tests.New(t, with...)
		if strings.HasSuffix(t.Name(), "/lists/query-builder") {
			// The regular seed rolls forward daily. Exercise both boundaries of the year in Hanoi.
			for _, group := range []struct {
				first, last int
				joined      string
			}{
				{1, 14, "2025-01-01T00:00:00+07:00"},
				{15, 28, "2025-12-31T23:59:00+07:00"},
				{29, 500, "2026-01-01T00:00:00+07:00"},
			} {
				joined, err := time.Parse(time.RFC3339, group.joined)
				if err != nil {
					t.Fatal(err)
				}
				if _, err := model.Query[models.Subscriber]().WhereBetween("id", group.first, group.last).
					Update(client.Context(), db.Values{"created_at": joined.UTC()}); err != nil {
					t.Fatal(err)
				}
			}
		}
		if strings.HasSuffix(t.Name(), "/authentication/recovery-code") || strings.HasSuffix(t.Name(), "/accounts/impersonation") {
			ctx := client.Context()
			digest, err := hash.Make(ctx, "forgeadmin-singlecode")
			if err != nil {
				t.Fatal(err)
			}
			if _, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Update(ctx, db.Values{
				"app_authentication_recovery_codes": crypt.NewEncrypted([]string{digest}),
			}); err != nil {
				t.Fatal(err)
			}
		}

		return client, halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	})
}
