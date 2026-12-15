package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/schema"
)

// Declarations is Go's half of builder parity: each file of the schema corpus that Go builds, by
// its path under conformance/corpus, such as "v1/text-input.json", with the function that builds
// the builder's part of each of its cases with the real builders, in the file's order.
type Declarations map[string]func(t testing.TB) []Parts

// Parts is the builder's part of a case of the schema corpus: the form, infolist, resource,
// dashboard and widget data that the case holds, which builder parity compares. What a page or a
// test gives the case, such as its name, its records and what it expects to see, stays out.
type Parts struct {
	Form      *schema.Form      `json:"form,omitzero"`
	Infolist  *schema.Infolist  `json:"infolist,omitzero"`
	Resource  *schema.Resource  `json:"resource,omitzero"`
	Dashboard *schema.Dashboard `json:"dashboard,omitzero"`
	// Data is each widget's data, by the widget's name.
	Data map[string]any `json:"data,omitzero"`
}

// builderParts are the members of a corpus case that a declaration builds.
var builderParts = []string{"form", "infolist", "resource", "dashboard", "data"}

// pageFilled are the members of a dashboard that the page that serves it fills in.
var pageFilled = []string{"url", "widgets"}

// Parity is builder parity's data: the files of the frozen corpus, and Go's entries of
// conformance/parity's known-missing.json and accepted.json.
type Parity struct {
	conformance string
	files       []string
	missing     []missing
	accepted    []accepted
}

// missing is a corpus file that a language doesn't build yet, named without its version
// directory and .json, with the phase that will.
type missing struct {
	Language string `json:"language"`
	File     string `json:"file"`
	Phase    string `json:"phase"`
	Corpus   string `json:"-"`
}

// accepted is a language's accepted difference from a corpus file, named as missing names it:
// the values that it builds at JSON pointers into the file's cases, and why.
type accepted struct {
	Language string                    `json:"language"`
	File     string                    `json:"file"`
	Replace  map[string]jsontext.Value `json:"replace"`
	Note     string                    `json:"note"`
	Corpus   string                    `json:"-"`
}

// corpusPath is the path under conformance/corpus, as Declarations keys it, of the file that
// known-missing.json and accepted.json name, in the schema version that the builders write.
func corpusPath(file string) string {
	return fmt.Sprintf("v%d/%s.json", schema.VersionNumber, file)
}

// ReadParity reads the files of the corpus and Go's entries of known-missing.json and
// accepted.json from conformance, the repository's conformance directory, and fails t when they
// can't be read or an accepted difference doesn't say why.
func ReadParity(t testing.TB, conformance string) *Parity {
	t.Helper()
	parity := &Parity{conformance: conformance}
	corpus := filepath.Join(conformance, "corpus")
	versions, err := os.ReadDir(corpus)
	if err != nil {
		t.Fatal(err)
	}
	for _, version := range versions {
		if !version.IsDir() {
			continue
		}
		files, err := os.ReadDir(filepath.Join(corpus, version.Name()))
		if err != nil {
			t.Fatal(err)
		}
		for _, file := range files {
			if strings.HasSuffix(file.Name(), ".json") {
				parity.files = append(parity.files, version.Name()+"/"+file.Name())
			}
		}
	}
	var known struct {
		Missing []missing `json:"missing"`
	}
	readJSON(t, filepath.Join(conformance, "parity", "known-missing.json"), &known)
	for _, entry := range known.Missing {
		if entry.Language == language {
			entry.Corpus = corpusPath(entry.File)
			parity.missing = append(parity.missing, entry)
		}
	}
	var differences struct {
		Accepted []accepted `json:"accepted"`
	}
	readJSON(t, filepath.Join(conformance, "parity", "accepted.json"), &differences)
	for _, entry := range differences.Accepted {
		if entry.Language != language {
			continue
		}
		if strings.TrimSpace(entry.Note) == "" {
			t.Fatalf("accepted.json's go difference of %s has no note: an accepted difference says why", entry.File)
		}
		entry.Corpus = corpusPath(entry.File)
		parity.accepted = append(parity.accepted, entry)
	}

	return parity
}

func readJSON(t testing.TB, path string, into any) {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(data, into); err != nil {
		t.Fatalf("%s: %v", path, err)
	}
}

// AssertCoverage fails t unless every file of the corpus is built in built or listed for Go in
// known-missing.json, with the phase that will build it, and not both, every declaration and
// every known-missing entry names a file of the corpus, and every accepted difference is of a
// file that Go builds.
func (p *Parity) AssertCoverage(t testing.TB, built Declarations) {
	t.Helper()
	var problems []string
	listed := func(file string) bool {
		return slices.ContainsFunc(p.missing, func(entry missing) bool { return entry.Corpus == file })
	}
	for _, file := range p.files {
		_, isBuilt := built[file]
		switch {
		case !isBuilt && !listed(file):
			problems = append(problems, file+" has no declaration and no known-missing entry")
		case isBuilt && listed(file):
			problems = append(problems, file+" is built, so it leaves known-missing.json")
		}
	}
	for _, file := range slices.Sorted(maps.Keys(built)) {
		if !slices.Contains(p.files, file) {
			problems = append(problems, file+" is declared but is no file of the corpus")
		}
	}
	for _, entry := range p.missing {
		if !slices.Contains(p.files, entry.Corpus) {
			problems = append(problems, "known-missing.json lists "+entry.Corpus+", which is no file of the corpus")
		}
		if strings.TrimSpace(entry.Phase) == "" {
			problems = append(problems, "known-missing.json names no phase for "+entry.Corpus)
		}
	}
	for _, entry := range p.accepted {
		if _, ok := built[entry.Corpus]; !ok {
			problems = append(problems, "accepted.json accepts a difference of "+entry.Corpus+", which Go doesn't build")
		}
	}
	if len(problems) > 0 {
		t.Fatalf("builder parity's coverage:\n  %s", strings.Join(problems, "\n  "))
	}
}

// AssertBuilds fails t unless each declaration in built builds the builder's part of each case of
// its corpus file exactly, with the values of Go's accepted differences in place of the file's,
// and each part that it builds is what the contract describes. The expected values are the frozen
// file's, which come from the contract and its rules, never from one language's output.
func (p *Parity) AssertBuilds(t testing.TB, built Declarations) {
	t.Helper()
	var failures []string
	for _, file := range slices.Sorted(maps.Keys(built)) {
		expected, err := p.cases(file)
		if err != nil {
			t.Fatal(err)
		}
		cases := built[file](t)
		if len(cases) != len(expected) {
			failures = append(failures, fmt.Sprintf("%s: the declaration builds %d cases, and the file holds %d", file, len(cases), len(expected)))
			continue
		}
		for i, parts := range cases {
			if failure := compareCase(file, i, expected[i], parts); failure != "" {
				failures = append(failures, failure)
			}
		}
	}
	if len(failures) > 0 {
		t.Fatalf("the builders no longer build the frozen corpus, whose files never change:\n  %s",
			strings.Join(failures, "\n  "))
	}
}

// cases returns the cases of the corpus file, each as JSON values by member, with Go's accepted
// differences in place of the file's values.
func (p *Parity) cases(file string) ([]map[string]any, error) {
	data, err := os.ReadFile(filepath.Join(p.conformance, "corpus", filepath.FromSlash(file)))
	if err != nil {
		return nil, err
	}
	decoded, err := decode(data)
	if err != nil {
		return nil, fmt.Errorf("%s: %w", file, err)
	}
	expected := dig(decoded, "cases")
	for _, entry := range p.accepted {
		if entry.Corpus != file {
			continue
		}
		for _, at := range slices.Sorted(maps.Keys(entry.Replace)) {
			value, err := decode(entry.Replace[at])
			if err != nil {
				return nil, fmt.Errorf("%s's go difference at %s: %w", file, at, err)
			}
			if _, ok := pointer(expected, at); !ok {
				return nil, fmt.Errorf("%s's go difference replaces %s, which isn't there", file, at)
			}
			if err := replace(expected, at, value); err != nil {
				return nil, fmt.Errorf("%s's go difference: %w", file, err)
			}
		}
	}
	list, ok := expected.([]any)
	if !ok {
		return nil, fmt.Errorf("%s holds no list of cases", file)
	}
	cases := make([]map[string]any, len(list))
	for i, item := range list {
		if cases[i], ok = item.(map[string]any); !ok {
			return nil, fmt.Errorf("%s's case %d isn't an object", file, i)
		}
	}

	return cases, nil
}

// compareCase returns why parts, the builder's part that a declaration built for the case at
// index of file, isn't the case's, or "" when it is, and the contract describes each part.
func compareCase(file string, index int, expected map[string]any, parts Parts) string {
	at := fmt.Sprintf("%s, case %d (%v)", file, index, expected["name"])
	encoded, err := json.Marshal(parts)
	if err != nil {
		return fmt.Sprintf("%s: the parts don't encode: %v", at, err)
	}
	decoded, err := decode(encoded)
	if err != nil {
		return fmt.Sprintf("%s: %v", at, err)
	}
	got, _ := decoded.(map[string]any)
	want := map[string]any{}
	for _, member := range builderParts {
		if value, ok := expected[member]; ok {
			want[member] = value
		}
	}
	if wanted, made := slices.Sorted(maps.Keys(want)), slices.Sorted(maps.Keys(got)); !slices.Equal(wanted, made) {
		return fmt.Sprintf("%s: the declaration builds %v, and the case holds %v", at, made, wanted)
	}
	// The page that serves a dashboard fills in its URL and the widgets that it shows, which the
	// contract's check takes from the case.
	served := map[string]any{}
	if dashboard, ok := want["dashboard"].(map[string]any); ok {
		declared := maps.Clone(dashboard)
		for _, key := range pageFilled {
			if value, ok := declared[key]; ok {
				served[key] = value
				delete(declared, key)
			}
		}
		want["dashboard"] = declared
	}
	builtDashboard, _ := got["dashboard"].(map[string]any)
	for _, key := range pageFilled {
		delete(builtDashboard, key)
	}
	if path, differs := difference(want, got, ""); differs {
		holds, _ := pointer(want, path)
		builds, _ := pointer(got, path)
		return fmt.Sprintf("%s: the builders differ at %s: expected %s, built %s", at, path, encode(holds), encode(builds))
	}
	if builtDashboard != nil {
		maps.Copy(builtDashboard, served)
	}
	// The case's widgets say which component each widget's data is for.
	if widgets, ok := expected["widgets"]; ok {
		got["widgets"] = widgets
	}
	checked, err := json.Marshal(got)
	if err != nil {
		return fmt.Sprintf("%s: %v", at, err)
	}
	contracted, err := CorpusParts(checked)
	if err != nil {
		return fmt.Sprintf("%s: %v", at, err)
	}
	var problems []string
	for _, part := range contracted {
		if err := Validate(part.Definition, part.Value); err != nil {
			problems = append(problems, fmt.Sprintf("%s, %s: %v", at, part.Name, err))
		}
	}

	return strings.Join(problems, "\n  ")
}
