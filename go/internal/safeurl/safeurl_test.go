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

func TestOnlyRelativeAndWebURLsTakeAPost(t *testing.T) {
	for location, want := range map[string]bool{
		"/admin/posts/1/actions/publish":                    true,
		"https://example.com/admin/posts/1/actions/publish": true,
		"mailto:ann@example.com":                            false,
		"javascript:alert(1)":                               false,
		"https://":                                          false,
	} {
		if got := IsWeb(location); got != want {
			t.Errorf("IsWeb(%q) is %t", location, got)
		}
	}
}

func TestAnAddressKeepsTheBasePathAndDropsWhatIsntAnAddress(t *testing.T) {
	for _, address := range []struct{ app, domain, path, want string }{
		{"http://localhost:8000/", "", "/admin", "http://localhost:8000/admin"},
		{"https://ann:secret@example.com/shop/?theme=dark#top", "", "/admin", "https://example.com/shop/admin"},
		{"https://example.com:8443/shop", "desk.example.com", "", "https://desk.example.com:8443/shop"},
		{"https://example.com", "", "", "https://example.com"},
		{"https://ann:se%cret@example.com", "", "/admin", "/admin"},
		{"", "", "/admin", "/admin"},
	} {
		if got := Address(address.app, address.domain, address.path); got != address.want {
			t.Errorf("%s below %q is %s, not %s", address.path, address.app, got, address.want)
		}
	}
}
