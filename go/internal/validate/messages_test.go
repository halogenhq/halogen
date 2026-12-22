package validate

import (
	"context"
	"encoding/json/v2"
	"io"
	"maps"
	"os"
	"strings"
	"testing"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/internal/messages"
)

type vector struct {
	Rules []struct {
		Rule string `json:"rule"`
		Kind string `json:"kind"`
		Key  string `json:"key"`
	} `json:"rules"`
	Own []string `json:"own"`
}

func readVector(t *testing.T) vector {
	t.Helper()
	file, err := os.ReadFile("../../../conformance/vectors/validation-messages.json")
	if err != nil {
		t.Fatal(err)
	}
	var read vector
	if err := json.Unmarshal(file, &read); err != nil {
		t.Fatal(err)
	}

	return read
}

func TestEachRuleReadsTheKeyThatTheVectorGivesIt(t *testing.T) {
	read := readVector(t)
	want := map[string]string{}
	keys := read.Own
	for _, rule := range read.Rules {
		name := rule.Rule
		if rule.Kind != "" {
			name += "." + rule.Kind
		}
		want[name] = rule.Key
		keys = append(keys, rule.Key)
	}
	if !maps.Equal(ruleKeys, want) {
		t.Errorf("the rules read the keys %v, not the vector's %v", ruleKeys, want)
	}
	for _, key := range keys {
		// A counted message has its forms under the key.
		if messages.Message(t.Context(), key) == key && messages.Message(t.Context(), key+".other") == key+".other" {
			t.Errorf("core's catalog has no message of %s", key)
		}
	}
}

// failing fails as a framework rule of its name fails, with the values of
// the message's places.
type failing struct{ name string }

var places = map[string]string{
	"max": "3", "min": "2", "value": "5", "values": "a, b", "other": "title", "date": "2026-12-01", "digits": "6", "format": "Y-m-d",
}

func (r failing) Validate(context.Context, validation.Field) error {
	return &validation.Failure{Rule: r.name, Replace: places}
}

type upload struct{}

func (upload) Name() string                 { return "photo.jpg" }
func (upload) Size() int64                  { return 4096 }
func (upload) ContentType() string          { return "image/jpeg" }
func (upload) Extension() string            { return "jpg" }
func (upload) Open() (io.ReadCloser, error) { return io.NopCloser(strings.NewReader("")), nil }

type kinds struct {
	Text   string          `json:"text"`
	Number float64         `json:"number"`
	Items  []string        `json:"items"`
	File   validation.File `json:"file"`
}

// The catalog's English is the framework's own message of each rule, for
// each kind of value that the vector names.
func TestCoreCatalogsEnglishIsTheFrameworksOwn(t *testing.T) {
	ctx := langtest.Words{}.In(t, "en")
	for _, rule := range readVector(t).Rules {
		target := kinds{Text: "abc", Number: 4, Items: []string{"a"}, File: upload{}}
		field := func(target *kinds) any {
			switch rule.Kind {
			case "numeric":
				return &target.Number
			case "array":
				return &target.Items
			case "file":
				return &target.File
			default:
				return &target.Text
			}
		}
		read := func(rules []validation.Rule) string {
			t.Helper()
			errs, err := validation.Validate(ctx, &target, Field{Ptr: field(&target), Rules: rules, Label: "headline"})
			if err != nil {
				t.Fatal(err)
			}
			for _, messages := range errs.All() {
				return strings.Join(messages, " ")
			}

			return ""
		}
		own := []validation.Rule{failing{name: rule.Rule}}
		if framework, catalog := read(own), read(WithMessages(own, nil)); framework == "" || framework != catalog {
			t.Errorf("%s reads %q in the catalog, and the framework words it %q", rule.Key, catalog, framework)
		}
	}
}
