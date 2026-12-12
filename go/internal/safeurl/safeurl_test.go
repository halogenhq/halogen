package safeurl

import "testing"

func TestRelativeURLsAndWebMailAndPhoneSchemesAreSafe(t *testing.T) {
	for _, location := range []string{
		"/blog/1",
		"blog/1",
		"/a:b",
		"?page=2",
		"#top",
		"//cdn.example.com/a.png",
		"https://example.com",
		"HTTP://example.com/a:b",
		"mailto:ann@example.com",
		"tel:+15550100",
	} {
		if !IsSafe(location) {
			t.Errorf("%q is refused", location)
		}
	}
}

func TestScriptAndOtherSchemesAreRefusedHoweverTheyAreWritten(t *testing.T) {
	for _, location := range []string{
		"javascript:alert(1)",
		"JavaScript:alert(1)",
		" javascript:x",
		"\x01javascript:x",
		"java\tscript:x",
		"java\nscript:x",
		"vbscript:x",
		"data:text/html,x",
		"file:///etc/passwd",
		"blob:https://example.com/1",
		"https://",
	} {
		if IsSafe(location) {
			t.Errorf("%q is safe", location)
		}
	}
}
