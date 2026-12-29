package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"path/filepath"
	"testing"
)

func TestASnapshotRedactsOnlyTheDefaultsThatDefaultFuncGives(t *testing.T) {
	schema := jsontext.Value(`{
		"form": {"components": [
			{"name": "user_id", "default": "60"},
			{"component": "Grid", "schema": [{"name": "status", "default": "draft"}]}
		]},
		"table": {"filters": [{"name": "user_id", "default": "60"}]}
	}`)
	got, err := declaredSchema(schema, []string{"user_id"})
	if err != nil {
		t.Fatal(err)
	}
	var resource struct {
		Form struct {
			Components []struct {
				Default string `json:"default"`
				Schema  []struct {
					Default string `json:"default"`
				} `json:"schema"`
			} `json:"components"`
		} `json:"form"`
		Table struct {
			Filters []struct {
				Default string `json:"default"`
			} `json:"filters"`
		} `json:"table"`
	}
	if err := json.Unmarshal(got, &resource); err != nil {
		t.Fatal(err)
	}
	if got := resource.Form.Components[0].Default; got != "[DefaultFunc]" {
		t.Errorf("the author's default reads %q", got)
	}
	if got := resource.Form.Components[1].Schema[0].Default; got != "draft" {
		t.Errorf("the status's default reads %q", got)
	}
	if got := resource.Table.Filters[0].Default; got != "60" {
		t.Errorf("the filter's default reads %q", got)
	}
}

type recorded struct {
	testing.TB
	failed bool
}

func (r *recorded) Helper() {}

func (r *recorded) Errorf(string, ...any) { r.failed = true }

func TestAMissingSnapshotIsWrittenAndFailsWhereCIIsSet(t *testing.T) {
	for ci, fails := range map[string]bool{"": false, "false": false, "true": true} {
		t.Setenv("CI", ci)
		path := filepath.Join(t.TempDir(), "snapshots", "posts.admin.json")
		run := func(snapshot string) bool {
			test := &recorded{TB: t}
			keep(test, path, []byte(snapshot))
			return test.failed
		}
		if got := run("{}\n"); got != fails {
			t.Errorf("with CI=%q, a missing snapshot fails: %t", ci, got)
		}
		if run("{}\n") {
			t.Errorf("with CI=%q, a snapshot that holds fails", ci)
		}
		if !run("[]\n") {
			t.Errorf("with CI=%q, a stale snapshot passes", ci)
		}
		if kept, err := os.ReadFile(path); err != nil || string(kept) != "[]\n" {
			t.Errorf("with CI=%q, the snapshot holds %q, %v", ci, kept, err)
		}
	}
}
