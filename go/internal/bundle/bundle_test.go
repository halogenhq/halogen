package bundle

import (
	"net/http"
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
