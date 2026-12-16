package names

import (
	"encoding/json/v2"
	"os"
	"testing"
	"unicode/utf8"
)

func TestStoredNamesAndCacheKeysAreTheVectors(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/stored-names.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Names []struct {
			Name   string `json:"name"`
			Stored string `json:"stored"`
		} `json:"names"`
		Keys []struct {
			Name  string   `json:"name"`
			Parts []string `json:"parts"`
			Key   string   `json:"key"`
		} `json:"keys"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Names) == 0 || len(vectors.Keys) == 0 {
		t.Fatal("stored-names.json has no names or no keys")
	}
	for _, c := range vectors.Names {
		if stored := Stored(c.Name); stored != c.Stored || utf8.RuneCountInString(stored) > 255 {
			t.Errorf("%s is stored as %s, not %s", c.Name, stored, c.Stored)
		}
	}
	for _, c := range vectors.Keys {
		if key := CacheKey(c.Name, c.Parts...); key != c.Key {
			t.Errorf("the key of %s is %s, not %s", c.Name, key, c.Key)
		}
	}
}
