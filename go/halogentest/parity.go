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
)

// Declarations is Go's half of builder parity: each declaration of conformance/parity/cases.json
// that Go builds, by its ID, such as "forms/text-input", with the function that builds its corpus
// file's cases with the real builders. A function returns the cases as values that encode to the
// file's JSON, in order.
type Declarations map[string]func(t testing.TB) []any

// Parity is builder parity's data: the cases of conformance/parity/cases.json, Go's entries of
// known-missing.json, and the frozen corpus that each case's declaration must build.
type Parity struct {
	conformance string
	cases       []parityCase
	missing     []missing
}

type parityCase struct {
	Declaration string `json:"declaration"`
	Corpus      string `json:"corpus"`
	// Overrides holds each language's accepted difference, under the language's name.
	Overrides map[string]jsontext.Value `json:",embed"`
}

// override is a language's accepted difference from a frozen file: the values it builds at JSON
// pointers into the file's cases, and why.
type override struct {
	Replace map[string]jsontext.Value `json:"replace"`
	Note    string                    `json:"note"`
}

type missing struct {
	Language    string `json:"language"`
	Declaration string `json:"declaration"`
	Phase       string `json:"phase"`
}

// ReadParity reads builder parity's cases and Go's known-missing entries from conformance, the
// repository's conformance directory, and fails t when they can't be read.
func ReadParity(t testing.TB, conformance string) *Parity {
	t.Helper()
	var cases struct {
		Cases []parityCase `json:"cases"`
	}
	readJSON(t, filepath.Join(conformance, "parity", "cases.json"), &cases)
	var known struct {
		Missing []missing `json:"missing"`
	}
	readJSON(t, filepath.Join(conformance, "parity", "known-missing.json"), &known)
	parity := &Parity{conformance: conformance, cases: cases.Cases}
	for _, entry := range known.Missing {
		if entry.Language == language {
			parity.missing = append(parity.missing, entry)
		}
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

// overrides returns each language's accepted difference of c, which must say why it differs.
func (c parityCase) overrides() (map[string]override, error) {
	out := map[string]override{}
	for name, value := range c.Overrides {
		var accepted override
		if err := json.Unmarshal(value, &accepted, json.RejectUnknownMembers(true)); err != nil {
			return nil, fmt.Errorf("%s's %s override isn't { replace, note }: %w", c.Declaration, name, err)
		}
		if strings.TrimSpace(accepted.Note) == "" {
			return nil, fmt.Errorf("%s's %s override has no note: an accepted difference says why", c.Declaration, name)
		}
		out[name] = accepted
	}

	return out, nil
}

// AssertCoverage fails t unless every case is built in built or listed for Go in known-missing.json,
// with the phase that will build it, no case is both, every declaration built is a case, and every
// file of the corpus is a case.
func (p *Parity) AssertCoverage(t testing.TB, built Declarations) {
	t.Helper()
	var problems []string
	named := map[string]bool{}
	for _, c := range p.cases {
		named[c.Declaration] = true
		listed := slices.ContainsFunc(p.missing, func(entry missing) bool { return entry.Declaration == c.Declaration })
		_, isBuilt := built[c.Declaration]
		switch {
		case !isBuilt && !listed:
			problems = append(problems, c.Declaration+" has no implementation and no known-missing entry")
		case isBuilt && listed:
			problems = append(problems, c.Declaration+" is built, so it leaves known-missing.json")
		}
		if _, err := c.overrides(); err != nil {
			problems = append(problems, err.Error())
		}
	}
	for _, id := range slices.Sorted(maps.Keys(built)) {
		if !named[id] {
			problems = append(problems, id+" is built but is no case of parity/cases.json")
		}
	}
	for _, entry := range p.missing {
		if !named[entry.Declaration] {
			problems = append(problems, "known-missing.json lists "+entry.Declaration+", which is no case")
		}
		if strings.TrimSpace(entry.Phase) == "" {
			problems = append(problems, "known-missing.json names no phase for "+entry.Declaration)
		}
	}
	mapped := map[string]bool{}
	for _, c := range p.cases {
		mapped[c.Corpus] = true
	}
	corpus := filepath.Join(p.conformance, "corpus")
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
			name := version.Name() + "/" + file.Name()
			if !mapped[name] {
				problems = append(problems, "the corpus file "+name+" is no case of parity/cases.json")
			}
		}
	}
	if len(problems) > 0 {
		t.Fatalf("builder parity's coverage:\n  %s", strings.Join(problems, "\n  "))
	}
}

// AssertBuilds fails t unless each declaration in built builds its corpus file's cases exactly, with
// the values of Go's accepted difference in place of the file's, and each part of each case that it
// builds is what the contract describes. The expected values are the frozen file's, which come from
// the contract and its rules, never from one language's output.
func (p *Parity) AssertBuilds(t testing.TB, built Declarations) {
	t.Helper()
	var failures []string
	for _, c := range p.cases {
		build, ok := built[c.Declaration]
		if !ok {
			continue
		}
		data, err := os.ReadFile(filepath.Join(p.conformance, "corpus", filepath.FromSlash(c.Corpus)))
		if err != nil {
			t.Fatal(err)
		}
		file, err := decode(data)
		if err != nil {
			t.Fatalf("%s: %v", c.Corpus, err)
		}
		expected := dig(file, "cases")
		overrides, err := c.overrides()
		if err != nil {
			t.Fatal(err)
		}
		if accepted, ok := overrides[language]; ok {
			for _, at := range slices.Sorted(maps.Keys(accepted.Replace)) {
				value, err := decode(accepted.Replace[at])
				if err != nil {
					t.Fatalf("%s's go override at %s: %v", c.Corpus, at, err)
				}
				if _, ok := pointer(expected, at); !ok {
					t.Fatalf("%s's go override replaces %s, which isn't there", c.Corpus, at)
				}
				if err := replace(expected, at, value); err != nil {
					t.Fatalf("%s's go override: %v", c.Corpus, err)
				}
			}
		}
		cases := build(t)
		encoded, err := json.Marshal(cases)
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s (%s): the cases don't encode: %v", c.Corpus, c.Declaration, err))
			continue
		}
		actual, err := decode(encoded)
		if err != nil {
			t.Fatal(err)
		}
		if at, differs := difference(expected, actual, ""); differs {
			name := ""
			if index := strings.Split(at, "/"); len(index) > 1 {
				if n, ok := pointer(expected, "/"+index[1]+"/name"); ok {
					name = fmt.Sprintf(", in the case %v", n)
				}
			}
			want, _ := pointer(expected, at)
			got, _ := pointer(actual, at)
			failures = append(failures, fmt.Sprintf("%s (%s): the builders differ at %s%s: expected %s, built %s",
				c.Corpus, c.Declaration, at, name, encode(want), encode(got)))
			continue
		}
		var built []jsontext.Value
		if err := json.Unmarshal(encoded, &built); err != nil {
			t.Fatal(err)
		}
		for i, value := range built {
			parts, err := CorpusParts(value)
			if err != nil {
				failures = append(failures, fmt.Sprintf("%s (%s), case %d: %v", c.Corpus, c.Declaration, i, err))
				continue
			}
			for _, part := range parts {
				if err := Validate(part.Definition, part.Value); err != nil {
					failures = append(failures, fmt.Sprintf("%s (%s), case %d, %s: %v", c.Corpus, c.Declaration, i, part.Name, err))
				}
			}
		}
	}
	if len(failures) > 0 {
		t.Fatalf("the builders no longer build the frozen corpus, whose files never change:\n  %s",
			strings.Join(failures, "\n  "))
	}
}
