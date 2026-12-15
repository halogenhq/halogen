package schema_test

import (
	"encoding/json/v2"
	"io/fs"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestLucideVersionIsTheContracts(t *testing.T) {
	file, err := fs.ReadFile(schema.Contract(), "icons.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	var icons struct {
		Defs struct {
			LucideVersion struct {
				Const string `json:"const"`
			} `json:"LucideVersion"`
		} `json:"$defs"`
	}
	if err := json.Unmarshal(file, &icons, json.RejectUnknownMembers(false)); err != nil {
		t.Fatal(err)
	}
	if schema.LucideVersion != icons.Defs.LucideVersion.Const {
		t.Errorf("LucideVersion is %s, and the contract's is %s", schema.LucideVersion, icons.Defs.LucideVersion.Const)
	}
}

func TestAnIconsConstantIsItsName(t *testing.T) {
	for icon, name := range map[schema.Icon]string{
		schema.IconEye:         "eye",
		schema.IconBookOpen:    "book-open",
		schema.IconArrowDown01: "arrow-down-0-1",
	} {
		if string(icon) != name {
			t.Errorf("%s is %q", name, icon)
		}
	}
}
