// Package parity is builder parity in Go (D62). Each case of
// conformance/parity/cases.json names a declaration, which
// declarations_test.go builds with Go's builders, and a frozen file of the
// schema corpus, whose cases the declaration must build exactly. The expected
// values are the file's, which come from the contract and its rules, never
// from one language's output. An accepted difference is the case's go field,
// which replaces the values at its JSON pointers and says why in its note.
//
// Every case is built here or listed for Go in
// conformance/parity/known-missing.json, with the phase that will build it.
package parity

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"
)

// language is the language whose overrides and known-missing entries this
// runner reads.
const language = "go"

// conformance is the repository's neutral test data, read where it lives.
var conformance = filepath.Join("..", "..", "..", "conformance")

// parityCase is a case of builder parity, with each language's accepted
// difference under the language's name.
type parityCase struct {
	Declaration string                    `json:"declaration"`
	Corpus      string                    `json:"corpus"`
	Overrides   map[string]jsontext.Value `json:",unknown"`
}

// override is a language's accepted difference from a frozen file: the
// values it builds at JSON pointers into the file's cases, and why.
type override struct {
	Replace map[string]any `json:"replace"`
	Note    string         `json:"note"`
}

// missing is a case that a language doesn't build yet, and the phase that
// will build it.
type missing struct {
	Language    string `json:"language"`
	Declaration string `json:"declaration"`
	Phase       string `json:"phase"`
}

func read(t *testing.T, path string, into any) {
	t.Helper()
	file, err := os.ReadFile(filepath.Join(conformance, path))
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(file, into); err != nil {
		t.Fatalf("%s: %v", path, err)
	}
}

func parityCases(t *testing.T) []parityCase {
	var file struct {
		Cases []parityCase `json:"cases"`
	}
	read(t, "parity/cases.json", &file)

	return file.Cases
}

func knownMissing(t *testing.T) []missing {
	var file struct {
		Missing []missing `json:"missing"`
	}
	read(t, "parity/known-missing.json", &file)

	return file.Missing
}

// TestEveryCaseIsBuiltOrKnownMissing fails on a case that Go neither builds
// nor lists as missing, on a case that it lists but builds, and on an entry
// that names no case or no phase.
func TestEveryCaseIsBuiltOrKnownMissing(t *testing.T) {
	cases := parityCases(t)
	listed := map[string]missing{}
	for _, entry := range knownMissing(t) {
		if entry.Language == language {
			listed[entry.Declaration] = entry
		}
	}
	declared := map[string]bool{}
	for _, c := range cases {
		declared[c.Declaration] = true
		_, built := declarations[c.Declaration]
		_, isMissing := listed[c.Declaration]
		switch {
		case !built && !isMissing:
			t.Errorf("%s has no implementation and no known-missing entry", c.Declaration)
		case built && isMissing:
			t.Errorf("%s is built, so it leaves known-missing.json", c.Declaration)
		}
	}
	for _, id := range slices.Sorted(maps.Keys(listed)) {
		if !declared[id] {
			t.Errorf("known-missing.json lists %s, which is no case", id)
		}
		if strings.TrimSpace(listed[id].Phase) == "" {
			t.Errorf("known-missing.json names no phase for %s", id)
		}
	}
	for _, id := range slices.Sorted(maps.Keys(declarations)) {
		if !declared[id] {
			t.Errorf("%s is built, but it is no case of parity/cases.json", id)
		}
	}
}

// TestTheBuildersBuildEveryCaseOfTheCorpus builds each declaration that Go
// implements and compares it with its frozen corpus file.
func TestTheBuildersBuildEveryCaseOfTheCorpus(t *testing.T) {
	for _, c := range parityCases(t) {
		build, ok := declarations[c.Declaration]
		if !ok {
			continue
		}
		t.Run(c.Declaration, func(t *testing.T) {
			var file struct {
				Cases []any `json:"cases"`
			}
			read(t, filepath.Join("corpus", c.Corpus), &file)
			var expected any = file.Cases
			if raw, ok := c.Overrides[language]; ok {
				var accepted override
				if err := json.Unmarshal(raw, &accepted, json.RejectUnknownMembers(true)); err != nil {
					t.Fatalf("the go override isn't { replace, note }: %v", err)
				}
				if strings.TrimSpace(accepted.Note) == "" {
					t.Fatal("the go override has no note: an accepted difference says why")
				}
				for pointer, value := range accepted.Replace {
					if err := replace(expected, pointer, value); err != nil {
						t.Fatalf("the go override replaces %s: %v", pointer, err)
					}
				}
			}

			values, err := build()
			if err != nil {
				t.Fatal(err)
			}
			built := make([]any, len(values))
			for i, value := range values {
				if err := json.Unmarshal(value, &built[i]); err != nil {
					t.Fatal(err)
				}
			}
			if path, ok := difference(expected, any(built), ""); ok {
				t.Errorf("%s: the builders differ at %s", c.Corpus, path)
			}
		})
	}
}

// difference returns the JSON pointer of the first place where actual
// differs from expected.
func difference(expected, actual any, path string) (string, bool) {
	switch expected := expected.(type) {
	case map[string]any:
		object, ok := actual.(map[string]any)
		if !ok {
			return path, true
		}
		keys := slices.Sorted(maps.Keys(expected))
		for key := range object {
			if _, ok := expected[key]; !ok {
				keys = append(keys, key)
			}
		}
		for _, key := range keys {
			if at, ok := difference(expected[key], object[key], path+"/"+key); ok {
				return at, true
			}
		}

		return "", false
	case []any:
		array, ok := actual.([]any)
		if !ok || len(array) != len(expected) {
			return path, true
		}
		for i := range expected {
			if at, ok := difference(expected[i], array[i], path+"/"+strconv.Itoa(i)); ok {
				return at, true
			}
		}

		return "", false
	default:
		return path, !reflect.DeepEqual(expected, actual)
	}
}

// replace sets the value at a JSON pointer into document.
func replace(document any, pointer string, value any) error {
	tokens := strings.Split(strings.TrimPrefix(pointer, "/"), "/")
	parent := document
	for i, token := range tokens {
		token = strings.NewReplacer("~1", "/", "~0", "~").Replace(token)
		last := i == len(tokens)-1
		switch node := parent.(type) {
		case map[string]any:
			if _, ok := node[token]; !ok {
				return fmt.Errorf("%s isn't there", pointer)
			}
			if last {
				node[token] = value
				return nil
			}
			parent = node[token]
		case []any:
			index, err := strconv.Atoi(token)
			if err != nil || index < 0 || index >= len(node) {
				return fmt.Errorf("%s isn't there", pointer)
			}
			if last {
				node[index] = value
				return nil
			}
			parent = node[index]
		default:
			return fmt.Errorf("%s isn't there", pointer)
		}
	}

	return nil
}
