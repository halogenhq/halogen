// Package smoke runs Shop's smoke cases, conformance/http/smoke, against Go
// Shop, each on Shop's seed in a database of its own: every case but those
// that known-missing.json lists, with the phase that will pass them.
package smoke

import (
	"bytes"
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io"
	"maps"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

// cases is the directory of Shop's smoke cases.
var cases = filepath.Join("..", "..", "..", "..", "conformance", "http", "smoke")

// httpCase is a case of conformance/http, as case.schema.json describes it.
type httpCase struct {
	Description string `json:"description"`
	Persona     string `json:"persona"`
	Steps       []struct {
		Request struct {
			Method  string            `json:"method"`
			Path    string            `json:"path"`
			Persona string            `json:"persona"`
			Query   map[string]any    `json:"query"`
			Headers map[string]string `json:"headers"`
			From    string            `json:"from"`
			JSON    jsontext.Value    `json:"json"`
			Form    map[string]any    `json:"form"`
			Inertia bool              `json:"inertia"`
		} `json:"request"`
		Response struct {
			Status    int            `json:"status"`
			Component string         `json:"component"`
			Redirect  string         `json:"redirect"`
			Props     map[string]any `json:"props"`
		} `json:"response"`
	} `json:"steps"`
}

func TestShopPassesItsSmokeCases(t *testing.T) {
	missing := knownMissing(t)
	files, err := filepath.Glob(filepath.Join(cases, "*.json"))
	if err != nil {
		t.Fatal(err)
	}
	for name := range missing {
		if !slices.Contains(files, filepath.Join(cases, name)) {
			t.Errorf("known-missing.json lists %s, which is no smoke case", name)
		}
	}
	for _, file := range files {
		name := filepath.Base(file)
		t.Run(strings.TrimSuffix(name, ".json"), func(t *testing.T) {
			if phase, ok := missing[name]; ok {
				t.Skipf("Go Shop passes it from %s", phase)
			}
			run(t, read[httpCase](t, file))
		})
	}
}

// run sends the case's steps in order, from one browser, and compares each
// response with the step's.
func run(t *testing.T, c httpCase) {
	client := tests.New(t)
	for i, step := range c.Steps {
		request := step.Request
		sender := client.WithoutRedirects()
		if persona := cmp.Or(request.Persona, c.Persona); persona != "" {
			user := member(t, client, persona)
			sender = sender.ActingAs(&user)
		}
		response := sender.Do(httpRequest(t, request.Method, request.Path, request.Query, request.Headers,
			request.From, request.JSON, request.Form, request.Inertia))

		at := fmt.Sprintf("step %d, %s %s", i+1, request.Method, request.Path)
		want := step.Response
		if response.Status != want.Status {
			t.Errorf("%s: the status is %d, not %d", at, response.Status, want.Status)
			continue
		}
		if want.Redirect != "" {
			location, err := url.Parse(response.Header.Get("Location"))
			if err != nil || location.RequestURI() != want.Redirect {
				t.Errorf("%s: it redirects to %q, not %s", at, response.Header.Get("Location"), want.Redirect)
			}
		}
		if want.Component != "" {
			response.AssertInertia(want.Component)
		}
		for _, key := range slices.Sorted(maps.Keys(want.Props)) {
			if key == "$etc" {
				continue
			}
			var problems []string
			match(want.Props[key], response.Prop[any](key), key, &problems)
			for _, problem := range problems {
				t.Errorf("%s: %s", at, problem)
			}
		}
	}
}

// httpRequest returns the request that a step sends: an Inertia visit with
// X-Inertia, a JSON body with Accept: application/json unless it is an
// Inertia visit, and its page as its Referer.
func httpRequest(t *testing.T, method, path string, query map[string]any, headers map[string]string, from string,
	body jsontext.Value, form map[string]any, inertia bool) *http.Request {
	t.Helper()
	target := path
	if len(query) > 0 {
		values := url.Values{}
		for key, value := range query {
			values.Set(key, fmt.Sprint(value))
		}
		target += "?" + values.Encode()
	}

	var reader io.Reader
	contentType := ""
	switch {
	case body != nil:
		reader, contentType = bytes.NewReader(body), "application/json"
	case form != nil:
		values := url.Values{}
		for key, value := range form {
			values.Set(key, fmt.Sprint(value))
		}
		reader, contentType = strings.NewReader(values.Encode()), "application/x-www-form-urlencoded"
	}
	request := httptest.NewRequest(method, target, reader)
	if contentType != "" {
		request.Header.Set("Content-Type", contentType)
	}
	if body != nil && !inertia {
		request.Header.Set("Accept", "application/json")
	}
	if inertia {
		request.Header.Set("X-Inertia", "true")
	}
	if from != "" {
		request.Header.Set("Referer", from)
	}
	for key, value := range headers {
		request.Header.Set(key, value)
	}

	return request
}

// member returns the seeded member of the team who first took role.
func member(t *testing.T, client *laraveltest.Client, role string) models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatalf("no member of the team is %s: %v", role, err)
	}

	return user
}

// match compares actual with want, where "$any" matches any value and an
// object with "$etc": true allows keys that it doesn't name, and adds a
// problem for each difference, at its path.
func match(want, actual any, at string, problems *[]string) {
	if want == "$any" {
		return
	}
	switch want := want.(type) {
	case map[string]any:
		object, ok := actual.(map[string]any)
		if !ok {
			*problems = append(*problems, fmt.Sprintf("%s is %v, not an object", at, actual))
			return
		}
		for _, key := range slices.Sorted(maps.Keys(want)) {
			if key == "$etc" {
				continue
			}
			value, ok := object[key]
			if !ok {
				*problems = append(*problems, fmt.Sprintf("%s.%s is missing", at, key))
				continue
			}
			match(want[key], value, at+"."+key, problems)
		}
		if want["$etc"] != true {
			for key := range object {
				if _, ok := want[key]; !ok {
					*problems = append(*problems, fmt.Sprintf("%s.%s isn't expected", at, key))
				}
			}
		}
	case []any:
		array, ok := actual.([]any)
		if !ok || len(array) != len(want) {
			*problems = append(*problems, fmt.Sprintf("%s is %v, not %v", at, actual, want))
			return
		}
		for i := range want {
			match(want[i], array[i], fmt.Sprintf("%s[%d]", at, i), problems)
		}
	default:
		if !reflect.DeepEqual(want, actual) {
			*problems = append(*problems, fmt.Sprintf("%s is %v, not %v", at, actual, want))
		}
	}
}

// knownMissing returns the cases that Go Shop doesn't pass yet, by file
// name, with the phase that will pass each.
func knownMissing(t *testing.T) map[string]string {
	file := read[struct {
		Missing []struct {
			Case  string `json:"case"`
			Phase string `json:"phase"`
		} `json:"missing"`
	}](t, "known-missing.json")
	missing := map[string]string{}
	for _, entry := range file.Missing {
		if strings.TrimSpace(entry.Phase) == "" {
			t.Errorf("known-missing.json names no phase for %s", entry.Case)
		}
		missing[entry.Case] = entry.Phase
	}

	return missing
}

func read[T any](t *testing.T, path string) T {
	t.Helper()
	var value T
	content, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(content, &value); err != nil {
		t.Fatalf("%s: %v", path, err)
	}

	return value
}
