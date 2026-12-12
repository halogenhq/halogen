// Package safeurl decides which URLs the panel lets a link, an action or a
// notification open: a relative URL, or one over the web, mail or the phone,
// never a scheme such as javascript: that would run script in the panel.
package safeurl

import (
	"net/url"
	"slices"
	"strings"
)

// schemes are the schemes that a URL may name.
var schemes = []string{"http", "https", "mailto", "tel"}

// IsSafe reports whether the panel may open location: a relative URL, or one
// whose scheme is http, https, mailto or tel. An empty location opens
// nothing, and isn't one.
func IsSafe(location string) bool {
	if location == "" {
		return false
	}
	parsed, err := url.Parse(location)
	if err != nil {
		return false
	}

	return parsed.Scheme == "" || slices.Contains(schemes, strings.ToLower(parsed.Scheme))
}
