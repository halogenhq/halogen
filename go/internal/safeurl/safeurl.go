// Package safeurl holds the panel's allow-list of the URLs that it links to
// from the host's data: URL actions, record URLs, entries, notifications'
// actions and runs, and the rich editor's links and images. The renderer
// checks them again in the browser. It also writes the address that the
// commands print of a panel.
package safeurl

import (
	"net/url"
	"slices"
	"strings"
)

// Schemes are the schemes that the panel links to. Any other, such as
// javascript: or data:, could run script in the panel.
var Schemes = []string{"http", "https", "mailto", "tel"}

// IsSafe reports whether location is relative, or has one of the Schemes,
// as a browser reads it: one that hides javascript: behind spaces, control
// characters, tabs, newlines or capitals is refused too.
func IsSafe(location string) bool {
	scheme, ok := Scheme(location)
	if !ok {
		return true
	}
	if !slices.Contains(Schemes, scheme) {
		return false
	}
	if scheme != "http" && scheme != "https" {
		return true
	}
	// A web URL needs a host, as the URL Standard's special schemes do.
	parsed, err := url.Parse(clean(location))

	return err == nil && parsed.Host != ""
}

// IsWeb reports whether location is relative, or a web URL with its host,
// as IsSafe reads it: where the panel may post, such as a notification's
// run.
func IsWeb(location string) bool {
	scheme, ok := Scheme(location)

	return !ok || (scheme == "http" || scheme == "https") && IsSafe(location)
}

// Address returns where a person opens path: below app, the application's
// URL with its base path, on domain in place of its host if one is given,
// and without the user, the query and the fragment that app may hold. It is
// path alone when app has no host.
func Address(app, domain, path string) string {
	parsed, err := url.Parse(app)
	if err != nil || parsed.Host == "" {
		return path
	}
	host := parsed.Host
	if domain != "" {
		host = domain
		if port := parsed.Port(); port != "" {
			host += ":" + port
		}
	}
	below := &url.URL{Scheme: parsed.Scheme, Host: host, Path: parsed.Path, RawPath: parsed.RawPath}

	return strings.TrimRight(below.JoinPath(path).String(), "/")
}

// The URL Standard's parser trims the C0 controls and spaces around a URL and removes every tab and newline.
func clean(location string) string {
	return strings.Map(func(r rune) rune {
		if r == '\t' || r == '\n' || r == '\r' {
			return -1
		}
		return r
	}, strings.TrimFunc(location, func(r rune) bool { return r <= ' ' }))
}

// Scheme returns location's scheme in lowercase, as a browser reads it, and
// false for a relative URL.
func Scheme(location string) (string, bool) {
	location = clean(location)
	for i, c := range []byte(location) {
		switch {
		case c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z':
		case i > 0 && (c >= '0' && c <= '9' || c == '+' || c == '-' || c == '.'):
		case i > 0 && c == ':':
			return strings.ToLower(location[:i]), true
		default:
			return "", false
		}
	}

	return "", false
}
