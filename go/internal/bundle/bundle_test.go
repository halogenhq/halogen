package bundle

import (
	"encoding/json/v2"
	"maps"
	"net/http"
	"os"
	"slices"
	"strconv"
	"testing"
	"testing/fstest"
)

func TestTheCompressedCopyGoesToAClientThatAcceptsBrotli(t *testing.T) {
	files := fstest.MapFS{
		"app.js":    {Data: []byte("plain")},
		"app.js.br": {Data: []byte("compressed")},
		"fonts.css": {Data: []byte("plain")},
	}
	for value, want := range map[string]bool{
		"br":                      true,
		"gzip, deflate, br, zstd": true,
		"gzip;q=1.0, BR ; q=0.5":  true,
		"br;q=0.001":              true,
		"":                        false,
		"gzip":                    false,
		"gzip, br;q=0":            false,
		"br;q=0.000, gzip":        false,
		"identity":                false,
		"*":                       false,
		"brotli":                  false,
	} {
		content, ok := Brotli(files, "app.js", http.Header{"Accept-Encoding": {value}})
		if ok != want || ok && string(content) != "compressed" {
			t.Errorf("a client that accepts %q gets %q, %t, not %t", value, content, ok, want)
		}
	}
	if _, ok := Brotli(files, "app.js", http.Header{}); ok {
		t.Error("a client that accepts nothing gets the compressed copy")
	}
	if _, ok := Brotli(files, "fonts.css", http.Header{"Accept-Encoding": {"br"}}); ok {
		t.Error("a file with no copy has one")
	}
}

func TestTheThemeContractIsCores(t *testing.T) {
	data, err := os.ReadFile("../../../packages/core/css/theme-contract.json")
	if err != nil {
		t.Fatal(err)
	}
	var versions map[string]any
	if err := json.Unmarshal(data, &versions); err != nil {
		t.Fatal(err)
	}
	if _, ok := versions[strconv.Itoa(ThemeContract)]; !ok || len(versions) != 1 {
		t.Errorf("core's theme-contract.json holds the versions %v, not version %d alone", slices.Sorted(maps.Keys(versions)), ThemeContract)
	}
}
