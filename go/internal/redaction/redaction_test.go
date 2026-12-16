package redaction

import (
	"encoding/json/jsontext"
	"testing"
)

func TestHostURLsTimestampsAndSecretsAreRedacted(t *testing.T) {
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
	got, err := Redact(schema, "http://localhost:8001/", jsontext.WithIndent("  "))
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
		t.Fatalf("the schema reads\n%s", got)
	}
}
