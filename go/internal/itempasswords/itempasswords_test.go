package itempasswords

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestTheItemsOfNestedListsAndBlocksKeepTheirPasswords(t *testing.T) {
	field := func(name string) bind.Input { return bind.Input{Field: bind.Field{Column: name}} }
	token := field("token")
	token.Password = true
	list := func(name string, blocks bool, kinds ...bind.ItemKind) bind.Input {
		input := field(name)
		input.Items = &bind.Items{Blocks: blocks, Kinds: kinds}
		return input
	}
	hooks := list("hooks", false, bind.ItemKind{Inputs: []bind.Input{field("url"), token}})
	form := []bind.Input{
		list("servers", false, bind.ItemKind{Inputs: []bind.Input{field("name"), hooks}}),
		list("parts", true, bind.ItemKind{Block: "key", Inputs: []bind.Input{field("label"), token}}, bind.ItemKind{Block: "text", Inputs: []bind.Input{field("body")}}),
	}
	passwords := &Passwords{Inputs: form, secret: []byte("key")}
	stored := func() schema.ResourceRecord {
		return schema.ResourceRecord{
			"servers": jsontext.Value(`[{"name":"a","hooks":[{"url":"/1","token":"s1"},{"url":"/2","token":"s2"}]},{"name":"b","hooks":[]}]`),
			"parts":   jsontext.Value(`[{"type":"text","data":{"body":"token"}},{"type":"key","data":{"label":"L","token":"s3"}},7]`),
		}
	}
	shown := stored()
	if err := passwords.Hide(shown, stored()); err != nil {
		t.Fatal(err)
	}
	for name, value := range shown {
		if strings.Contains(string(value), `"s`) && strings.Contains(string(value), `"token":"s`) || !strings.Contains(string(value), itemKey) {
			t.Errorf("%s shows %s", name, value)
		}
	}

	// The server's hooks move to another server, and its first comes last.
	var servers []map[string]any
	if err := json.Unmarshal(shown["servers"], &servers); err != nil {
		t.Fatal(err)
	}
	moved := servers[0]["hooks"].([]any)
	servers[0]["hooks"], servers[1]["hooks"] = []any{}, []any{moved[1], moved[0]}
	sent, err := json.Marshal(servers)
	if err != nil {
		t.Fatal(err)
	}
	kept, lost, err := passwords.Keep(map[string]jsontext.Value{"servers": sent, "parts": shown["parts"]}, stored())
	if err != nil || len(lost) != 0 {
		t.Fatalf("lost %v: %v", lost, err)
	}
	for name, want := range map[string]string{
		"servers": `[{"hooks":[],"name":"a"},{"hooks":[{"token":"s2","url":"/2"},{"token":"s1","url":"/1"}],"name":"b"}]`,
		"parts":   `[{"data":{"body":"token"},"type":"text"},{"data":{"label":"L","token":"s3"},"type":"key"},7]`,
	} {
		if string(kept[name]) != want {
			t.Errorf("%s keeps %s, want %s", name, kept[name], want)
		}
	}

	_, lost, err = passwords.Keep(map[string]jsontext.Value{"parts": jsontext.Value(`[{"type":"key","data":{"label":"L"}}]`)}, stored())
	if err != nil || lost["parts"] == nil {
		t.Errorf("lost %v: %v", lost, err)
	}
}
