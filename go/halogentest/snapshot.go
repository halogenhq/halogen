package halogentest

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http"
	"os"
	"path/filepath"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/internal/redaction"
)

// AssertSchemaSnapshot asserts that the schema of resource, as user, whose role is role, sees it in
// the panel whose ID is panel, is the one in testdata/snapshots/<slug>.<role>.json beside the test,
// such as posts.admin.json. A stale snapshot is written again and the test fails, so that a change
// to what a role may see shows in the diff of its own file, to review and commit. A missing one is
// written, and fails where CI is set. In a panel with tenants, the schema is the one under user's
// default tenant.
//
// The snapshot is the schema that every page of the resource sends, its form and its list's table,
// with no relationship filter's options, which are records rather than what the role may see, and no
// drawings of the icons that it names.
// Before it is compared, it is redacted so that it holds the same on every run and machine:
//
//   - the application's URL, APP_URL, which begins the host URLs, reads {APP_URL};
//   - a date and time, such as a field's default of now, reads [timestamp];
//   - the value of a CSRF token, a password, a secret or an API key, by its key, such as _token,
//     csrfToken, password, client_secret or api_key, reads [redacted], and so does a URL's
//     signature;
//   - the default that a field's DefaultFunc gives the request, such as the user's own key as a
//     post's author, reads [DefaultFunc].
//
// A test acts as a seeded user of the role:
//
//	func TestAnEditorSeesThePostWithoutItsFee(t *testing.T) {
//		client := tests.New(t)
//		halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Posts(), staff(t, client, models.RoleEditor), models.RoleEditor)
//	}
func AssertSchemaSnapshot[M any, U auth.Authenticatable, R ~string](t testing.TB, client *laraveltest.Client, panel string, resource *halogen.Resource[M, U], user *U, role R) {
	t.Helper()
	hook := hooked(t, resource)
	if err := hook.Boot(); err != nil {
		t.Fatalf("the snapshot's resource doesn't boot: %v", err)
	}
	slug := resource.Labels().Slug
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return WithMultiFactorChallengePassed(ctx, user)
	})
	list := newResourceURLs(t, client.Context(), browser, panel, slug, hook.IsSimple()).route("index")
	response := browser.Get(list)
	if response.Status != http.StatusOK {
		t.Fatalf("the %s list answers %d as %s", slug, response.Status, role)
	}
	p, err := contract.ReadPage(response)
	if err != nil {
		t.Fatalf("the %s list: %v", slug, err)
	}
	for _, problem := range contract.CheckPage(p, false) {
		t.Errorf("the %s list: %s", slug, problem)
	}
	declared, err := declaredSchema(p.Props["resource"], hook.DefaultFuncColumns())
	if err != nil {
		t.Fatalf("the %s schema: %v", slug, err)
	}
	snapshot, err := redaction.Redact(declared, config.From(client.Context()).App.URL, jsontext.WithIndent("  "))
	if err != nil {
		t.Fatalf("the %s schema: %v", slug, err)
	}
	keep(t, filepath.Join("testdata", "snapshots", slug+"."+string(role)+".json"), snapshot)
}

func keep(t testing.TB, path string, snapshot []byte) {
	t.Helper()
	actual, err := os.ReadFile(path)
	if err == nil && bytes.Equal(actual, snapshot) {
		return
	}
	isMissing := errors.Is(err, os.ErrNotExist)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, snapshot, 0o644); err != nil {
		t.Fatal(err)
	}
	switch ci := os.Getenv("CI"); {
	case !isMissing:
		t.Errorf("%s was stale and has been rewritten; review and commit it", path)
	case ci != "" && ci != "false":
		t.Errorf("%s doesn't exist: run the test on your machine, which writes it, and commit it", path)
	}
}

func declaredSchema(schema jsontext.Value, defaultFuncColumns []string) (jsontext.Value, error) {
	var resource map[string]jsontext.Value
	if err := json.Unmarshal(schema, &resource); err != nil {
		return nil, err
	}
	delete(resource, "iconNodes")
	if form, ok := resource["form"]; ok {
		form, err := redaction.Defaults(form, defaultFuncColumns)
		if err != nil {
			return nil, err
		}
		resource["form"] = form
	}

	return json.Marshal(resource, json.Deterministic(true))
}
