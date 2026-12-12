package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"testing"
)

func TestASnapshotSortsAndRedactsHostURLsTimestampsAndSecrets(t *testing.T) {
	schema := jsontext.Value(`{
		"url": "http://localhost:8001/admin/posts?page=2",
		"download": "http://localhost:8001/files/cover.png?expires=1700000000&signature=a1b2",
		"elsewhere": "https://example.com/feed",
		"default": "2026-12-04T10:00:00Z",
		"local": "2026-12-04 10:00:00",
		"date": "2026-12-04",
		"time": "10:00",
		"_token": "csrf",
		"csrfToken": "csrf",
		"props": [{"client_secret": {"nested": "s3cret"}, "apiKey": "k", "name": "password"}]
	}`)
	got, err := redact(schema, "http://localhost:8001")
	if err != nil {
		t.Fatal(err)
	}
	want := `{
  "_token": "[redacted]",
  "csrfToken": "[redacted]",
  "date": "2026-12-04",
  "default": "[timestamp]",
  "download": "{APP_URL}/files/cover.png?expires=1700000000&signature=[redacted]",
  "elsewhere": "https://example.com/feed",
  "local": "[timestamp]",
  "props": [
    {
      "apiKey": "[redacted]",
      "client_secret": "[redacted]",
      "name": "password"
    }
  ],
  "time": "10:00",
  "url": "{APP_URL}/admin/posts?page=2"
}
`
	if string(got) != want {
		t.Fatalf("the snapshot reads\n%s", got)
	}
}

func TestASnapshotRedactsOnlyTheDefaultsThatDefaultFuncGives(t *testing.T) {
	schema := jsontext.Value(`{
		"form": {"components": [
			{"name": "user_id", "default": "60"},
			{"component": "Grid", "schema": [{"name": "status", "default": "draft"}]}
		]},
		"table": {"filters": [{"name": "user_id", "default": "60"}]}
	}`)
	got, err := redactDefaultFuncs(schema, []string{"user_id"})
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
