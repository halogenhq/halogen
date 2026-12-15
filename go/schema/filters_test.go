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

var filters = []string{"DateFilter", "QueryBuilder", "QueryFilter", "SelectFilter", "TernaryFilter", "TrashedFilter"}

func TestEveryFilterOfTheCorpusReadsAndWritesAsItsBuiltinAndOpensAsItself(t *testing.T) {
	files := jsonFiles(t, filepath.Join(conformance, "corpus", "v1"))
	seen := map[string]bool{}
	var failures []string
	for _, file := range slices.Sorted(maps.Keys(files)) {
		var corpus any
		if err := json.Unmarshal(files[file], &corpus); err != nil {
			t.Fatalf("%s: %v", file, err)
		}
		components(corpus, func(name string, object map[string]any) {
			if !slices.Contains(filters, name) {
				return
			}
			seen[name] = true
			value, err := json.Marshal(object)
			if err != nil {
				t.Fatal(err)
			}
			if err := roundTrip[schema.BuiltinFilter](value); err != nil {
				failures = append(failures, fmt.Sprintf("%s: %s %v", file, name, err))
				return
			}
			var builtin schema.BuiltinFilter
			if err := json.Unmarshal(value, &builtin); err != nil {
				t.Fatal(err)
			}
			open, err := schema.FilterOf(builtin)
			if err != nil {
				failures = append(failures, fmt.Sprintf("%s: %s doesn't open: %v", file, name, err))
				return
			}
			written, err := json.Marshal(open)
			if err != nil {
				t.Fatal(err)
			}
			if err := same(value, written); err != nil {
				failures = append(failures, fmt.Sprintf("%s: %s opens otherwise: %v", file, name, err))
			}
		})
	}
	for _, name := range filters {
		if !seen[name] {
			failures = append(failures, fmt.Sprintf("the corpus draws no %s", name))
		}
	}
	if len(failures) > 0 {
		t.Fatal(strings.Join(failures, "\n"))
	}
}

func TestASelectFiltersOptionsKeepTheirOrder(t *testing.T) {
	options := schema.FilterOptions{{Value: "review", Label: "In review"}, {Value: "draft", Label: "Draft"}}
	written, err := json.Marshal(options)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"review":"In review","draft":"Draft"}`; string(written) != want {
		t.Errorf("the options write %s, not %s", written, want)
	}
	var read schema.FilterOptions
	if err := json.Unmarshal(written, &read); err != nil {
		t.Fatal(err)
	}
	if !slices.Equal(read, options) {
		t.Errorf("the options read back as %+v", read)
	}
	for _, value := range []string{`["draft"]`, `{"draft":1}`} {
		if err := json.Unmarshal(jsontext.Value(value), &read); err == nil {
			t.Errorf("%s reads as options", value)
		}
	}
}

func TestABuiltinFilterOfNoKindDoesntWrite(t *testing.T) {
	if _, err := json.Marshal(schema.BuiltinFilter{}); err == nil {
		t.Error("an empty built-in filter writes")
	}
	var read schema.BuiltinFilter
	if err := json.Unmarshal(jsontext.Value(`{"component":"VenueRadius","name":"near","label":"Near"}`), &read); err == nil {
		t.Error("a host's filter reads as a built-in")
	}
}
