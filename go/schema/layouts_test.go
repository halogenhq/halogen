package schema_test

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/schema"
)

var layouts = []string{
	"Callout", "EmptyState", "Fieldset", "Flex", "FusedGroup", "Grid", "Group", "Icon", "Image", "Section",
	"Step", "Tab", "Tabs", "Text", "UnorderedList", "Wizard",
}

// components calls found with every object under value that names its component.
func components(value any, found func(name string, object map[string]any)) {
	switch value := value.(type) {
	case map[string]any:
		if name, ok := value["component"].(string); ok {
			found(name, value)
		}
		for _, inner := range value {
			components(inner, found)
		}
	case []any:
		for _, inner := range value {
			components(inner, found)
		}
	}
}

func TestEveryLayoutOfTheCorpusReadsAndWritesAsItsBuiltin(t *testing.T) {
	files := jsonFiles(t, filepath.Join(conformance, "corpus", "v1"))
	seen := map[string]bool{}
	var failures []string
	for _, file := range slices.Sorted(maps.Keys(files)) {
		var corpus any
		if err := json.Unmarshal(files[file], &corpus); err != nil {
			t.Fatalf("%s: %v", file, err)
		}
		components(corpus, func(name string, object map[string]any) {
			if !slices.Contains(layouts, name) {
				return
			}
			seen[name] = true
			value, err := json.Marshal(object)
			if err != nil {
				t.Fatal(err)
			}
			if err := roundTrip[schema.BuiltinComponent](value); err != nil {
				failures = append(failures, fmt.Sprintf("%s: %s %v", file, name, err))
			}
		})
	}
	for _, name := range layouts {
		if !seen[name] {
			failures = append(failures, fmt.Sprintf("the corpus draws no %s", name))
		}
	}
	if len(failures) > 0 {
		t.Fatal(strings.Join(failures, "\n"))
	}
}

func TestASectionFooterKeepsABuiltinApartFromAFormAction(t *testing.T) {
	for _, value := range []string{`"saveSection"`, `{"label":"Reset","name":"reset","requiresConfirmation":false}`} {
		if err := roundTrip[schema.SectionFooterAction](jsontext.Value(value)); err != nil {
			t.Errorf("%s %v", value, err)
		}
	}
	if _, err := json.Marshal(schema.SectionFooterAction{}); err == nil {
		t.Error("an empty footer action writes")
	}
}

func TestASectionHeaderKeepsAFormActionApartFromARecordAction(t *testing.T) {
	for _, value := range []string{
		`{"label":"Publish now","name":"publish-now","requiresConfirmation":false}`,
		`{"action":{"label":"Publish","name":"publish","requiresConfirmation":true},"state":{}}`,
	} {
		if err := roundTrip[schema.SectionHeaderAction](jsontext.Value(value)); err != nil {
			t.Errorf("%s %v", value, err)
		}
	}
	if _, err := json.Marshal(schema.SectionHeaderAction{}); err == nil {
		t.Error("an empty header action writes")
	}
}

func TestColumnSpansStayWithinTheGrid(t *testing.T) {
	for _, raw := range []string{"0", "-1", "256"} {
		var span schema.ColumnSpan
		if err := json.Unmarshal([]byte(raw), &span); err == nil {
			t.Errorf("accepted a span of %s", raw)
		}
	}
	for span, want := range map[schema.ColumnSpan]string{
		{}:                        "1",
		schema.NewColumnSpan(-1):  "1",
		schema.NewColumnSpan(256): "255",
		schema.ColumnSpanFull:     `"full"`,
	} {
		got, err := json.Marshal(span)
		if err != nil || string(got) != want {
			t.Errorf("span %v wrote %s, want %s (error %v)", span, got, want, err)
		}
	}
}
