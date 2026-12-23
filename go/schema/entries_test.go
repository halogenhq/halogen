package schema_test

import (
	"encoding/json/v2"
	"fmt"
	"maps"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/schema"
)

var entries = []string{"CodeEntry", "ColorEntry", "FileEntry", "IconEntry", "ImageEntry", "KeyValueEntry", "RepeatableEntry", "TextEntry"}

func TestEveryEntryOfTheCorpusReadsAndWritesAsItsBuiltin(t *testing.T) {
	files := jsonFiles(t, filepath.Join(suites, "corpus", "v1"))
	seen := map[string]bool{}
	var failures []string
	for _, file := range slices.Sorted(maps.Keys(files)) {
		var corpus any
		if err := json.Unmarshal(files[file], &corpus); err != nil {
			t.Fatalf("%s: %v", file, err)
		}
		components(corpus, func(name string, object map[string]any) {
			if !slices.Contains(entries, name) {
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
	for _, name := range entries {
		if !seen[name] {
			failures = append(failures, fmt.Sprintf("the corpus draws no %s", name))
		}
	}
	if len(failures) > 0 {
		t.Fatal(strings.Join(failures, "\n"))
	}
}
