package halogentest

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
)

// redacted is what a redacted value reads in a snapshot.
const redacted = "[redacted]"

// AssertSchemaSnapshot asserts that the schema of resource, as user, whose role is role, sees it in
// the panel whose ID is panel, is the one in testdata/snapshots/<slug>.<role>.json beside the test,
// such as posts.admin.json. A missing or stale snapshot is written and the test fails, so that a
// change to what a role may see shows in the diff of its own file, to review and commit. In a panel
// with tenants, the schema is the one under user's default tenant.
//
// The snapshot is the schema that every page of the resource sends, its form and its list's table,
// with no relationship filter's options, which are records rather than what the role may see.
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
	p, err := readPage(response)
	if err != nil {
		t.Fatalf("the %s list: %v", slug, err)
	}
	for _, problem := range checkPage(p, false) {
		t.Errorf("the %s list: %s", slug, problem)
	}
	declared, err := redactDefaultFuncs(p.Props["resource"], hook.DefaultFuncColumns())
	if err != nil {
		t.Fatalf("the %s schema: %v", slug, err)
	}
	snapshot, err := redact(declared, strings.TrimSuffix(config.From(client.Context()).App.URL, "/"))
	if err != nil {
		t.Fatalf("the %s schema: %v", slug, err)
	}
	path := filepath.Join("testdata", "snapshots", slug+"."+string(role)+".json")
	actual, err := os.ReadFile(path)
	if err == nil && bytes.Equal(actual, snapshot) {
		return
	}
	what := "was stale and has been rewritten"
	if errors.Is(err, os.ErrNotExist) {
		what = "didn't exist and has been written"
	}
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, snapshot, 0o644); err != nil {
		t.Fatal(err)
	}
	t.Errorf("%s %s; review and commit it", path, what)
}

// redactDefaultFuncs returns schema, a resource's, with the default of each field of its form
// over one of columns, whose DefaultFunc gives it for the request, redacted.
func redactDefaultFuncs(schema jsontext.Value, columns []string) (jsontext.Value, error) {
	if len(columns) == 0 {
		return schema, nil
	}
	var resource map[string]jsontext.Value
	if err := json.Unmarshal(schema, &resource); err != nil {
		return nil, err
	}
	form, ok := resource["form"]
	if !ok {
		return schema, nil
	}
	form, err := redactDefaults(form, columns)
	if err != nil {
		return nil, err
	}
	resource["form"] = form

	return json.Marshal(resource, json.Deterministic(true))
}

// redactDefaults returns value, a part of a form, with the default of each field over one of
// columns redacted.
func redactDefaults(value jsontext.Value, columns []string) (jsontext.Value, error) {
	switch value.Kind() {
	case '{':
		var object map[string]jsontext.Value
		if err := json.Unmarshal(value, &object); err != nil {
			return nil, err
		}
		var name string
		if raw, ok := object["name"]; ok && raw.Kind() == '"' {
			if err := json.Unmarshal(raw, &name); err != nil {
				return nil, err
			}
		}
		for key, member := range object {
			if key == "default" && slices.Contains(columns, name) {
				object[key] = jsontext.Value(`"[DefaultFunc]"`)
				continue
			}
			redacted, err := redactDefaults(member, columns)
			if err != nil {
				return nil, err
			}
			object[key] = redacted
		}
		return json.Marshal(object, json.Deterministic(true))
	case '[':
		var items []jsontext.Value
		if err := json.Unmarshal(value, &items); err != nil {
			return nil, err
		}
		for i, item := range items {
			redacted, err := redactDefaults(item, columns)
			if err != nil {
				return nil, err
			}
			items[i] = redacted
		}
		return json.Marshal(items)
	}

	return value, nil
}

// redact returns value, indented, with its host URLs, timestamps and secrets redacted (see
// AssertSchemaSnapshot), where appURL is the application's URL without its trailing slash. It sorts
// each object's members, since a component's props come from a map, which has no order.
func redact(value jsontext.Value, appURL string) ([]byte, error) {
	value = slices.Clone(value)
	if err := value.Canonicalize(); err != nil {
		return nil, err
	}
	decoder := jsontext.NewDecoder(bytes.NewReader(value))
	var out bytes.Buffer
	encoder := jsontext.NewEncoder(&out, jsontext.WithIndent("  "))
	for {
		token, err := decoder.ReadToken()
		if errors.Is(err, io.EOF) {
			break
		}
		if err != nil {
			return nil, err
		}
		if token.Kind() != '"' {
			if err := encoder.WriteToken(token); err != nil {
				return nil, err
			}
			continue
		}
		text := token.String()
		if kind, length := decoder.StackIndex(decoder.StackDepth()); kind == '{' && length%2 == 1 {
			if err := encoder.WriteToken(token); err != nil {
				return nil, err
			}
			if isSecret(text) {
				if err := decoder.SkipValue(); err != nil {
					return nil, err
				}
				if err := encoder.WriteToken(jsontext.String(redacted)); err != nil {
					return nil, err
				}
			}
			continue
		}
		if err := encoder.WriteToken(jsontext.String(redactText(text, appURL))); err != nil {
			return nil, err
		}
	}

	return out.Bytes(), nil
}

// redactText returns text, a string of the schema, with a timestamp, the application's URL and a
// URL's signature redacted.
func redactText(text, appURL string) string {
	if isTimestamp(text) {
		return "[timestamp]"
	}
	if appURL != "" && strings.HasPrefix(text, appURL) {
		text = "{APP_URL}" + text[len(appURL):]
	}
	url, query, ok := strings.Cut(text, "?")
	if !ok {
		return text
	}
	pairs := strings.Split(query, "&")
	for i, pair := range pairs {
		if name, _, _ := strings.Cut(pair, "="); name == "signature" {
			pairs[i] = "signature=" + redacted
		}
	}

	return url + "?" + strings.Join(pairs, "&")
}

// isSecret reports whether the value of key is a CSRF token, a password, a secret or an API key,
// by its name in any case, with or without _ and -.
func isSecret(key string) bool {
	key = strings.ToLower(strings.NewReplacer("_", "", "-", "").Replace(key))
	for _, name := range []string{"token", "csrf", "xsrf", "password", "secret", "apikey"} {
		if strings.HasSuffix(key, name) {
			return true
		}
	}

	return false
}

// timestampLayouts are the dates and times that a snapshot redacts, with or without an offset. A
// date alone holds from run to run.
var timestampLayouts = []string{time.RFC3339Nano, "2006-01-02T15:04:05.999999999", "2006-01-02 15:04:05.999999999", "2006-01-02T15:04", "2006-01-02 15:04"}

// isTimestamp reports whether text is a date and time, such as 2026-12-04T10:00:00Z or
// 2026-12-04 10:00:00.
func isTimestamp(text string) bool {
	for _, layout := range timestampLayouts {
		if _, err := time.Parse(layout, text); err == nil {
			return true
		}
	}

	return false
}
