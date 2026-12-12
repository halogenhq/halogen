package safeurl_test

import (
	"testing"

	"halogenhq.dev/halogen/internal/safeurl"
)

func TestOnlyTheWebMailAndThePhoneOpen(t *testing.T) {
	for location, safe := range map[string]bool{
		"/admin/forge/posts/1":   true,
		"https://theforge.test":  true,
		"HTTP://theforge.test":   true,
		"mailto:ada@example.com": true,
		"tel:+84123":             true,
		"javascript:alert(1)":    false,
		"JavaScript:x":           false,
		"data:text/html,x":       false,
		"":                       false,
		"%zz":                    false,
	} {
		if got := safeurl.IsSafe(location); got != safe {
			t.Errorf("IsSafe(%q) = %t, want %t", location, got, safe)
		}
	}
}
