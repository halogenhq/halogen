package redirects

import (
	"net/url"
	"slices"
	"strings"
	"unicode/utf8"
)

// How many characters of an address the tables hold.
const longest = 512

// link from its path on, without its scheme and host:
// https://example.com/about/?tab=team is /about/?tab=team.
func relative(link string) string {
	link = strings.TrimSpace(link)
	if strings.HasPrefix(link, "/") {
		return link
	}
	if _, rest, ok := strings.Cut(link, "://"); ok {
		_, path, _ := strings.Cut(rest, "/")

		return "/" + path
	}

	return "/" + link
}

// PathOf returns the path of link, decoded, without its scheme and host, its
// query string and fragment, or a trailing slash:
// https://example.com/b%C3%A0i/?utm_source=x is /bài.
func PathOf(link string) string {
	path := relative(link)
	if end := strings.IndexAny(path, "?#"); end >= 0 {
		path = path[:end]
	}
	if path = strings.TrimRight(path, "/"); path == "" {
		path = "/"
	}
	// No database keeps a path that decodes to anything but text.
	if decoded, err := url.PathUnescape(path); err == nil && utf8.ValidString(decoded) && !hasControl(decoded) {
		return decoded
	}

	return path
}

func hasControl(text string) bool {
	return strings.ContainsFunc(text, func(r rune) bool { return r < ' ' || r == 0x7f })
}

// What comes before the /* that a pattern ends in: /blog of /blog/*.
func sectionOf(address string) (string, bool) { return strings.CutSuffix(address, "/*") }

// Whether the * of address, if it has one, is the whole of its last segment.
func hasValidWildcard(address string) bool {
	section, _ := sectionOf(address)

	return !strings.Contains(section, "*")
}

// The addresses that a redirect of path may have, the nearest first: /a/b,
// /a/b/*, /a/* and /* for /a/b.
func addressesFor(path string) []string {
	addresses := []string{path}
	section := strings.TrimRight(path, "/")
	for {
		addresses = append(addresses, section+"/*")
		slash := strings.LastIndexByte(section, '/')
		if slash < 0 {
			break
		}
		section = section[:slash]
	}

	return slices.DeleteFunc(addresses, func(address string) bool { return !fits(address) })
}

// Whether the tables hold the whole of address.
func fits(address string) bool { return utf8.RuneCountInString(address) <= longest }

// Where the redirect from from to to leads path: a * of to takes what path
// has past the section of from.
func filled(from, to, path string) string {
	old, ok := sectionOf(from)
	section, fills := sectionOf(to)
	if !ok || !fills {
		return to
	}
	rest := strings.TrimLeft(strings.TrimPrefix(path, old), "/")
	switch {
	case rest != "":
		return section + (&url.URL{Path: "/" + rest}).EscapedPath()
	case section == "":
		return "/"
	}

	return section
}

// Whether address is a path of the website, or an address of one of origins.
func isAllowed(address string, origins []string) bool {
	if hasControl(address) {
		return false
	}
	if strings.HasPrefix(address, "/") {
		// A browser reads these as another website's address.
		return !strings.HasPrefix(address, "//") && !strings.HasPrefix(address, `/\`)
	}

	return slices.ContainsFunc(origins, func(origin string) bool {
		rest, ok := strings.CutPrefix(address, origin)
		return ok && (rest == "" || strings.ContainsRune("/?#", rune(rest[0])))
	})
}

// Whether origin is a scheme and a host with nothing after them, as in
// https://shop.example.
func isOrigin(origin string) bool {
	parsed, err := url.Parse(origin)

	return err == nil && (parsed.Scheme == "http" || parsed.Scheme == "https") && parsed.Hostname() != "" && parsed.Scheme+"://"+parsed.Host == origin
}

// address as a Location header holds it, with the query string that the
// visitor came with.
func location(address, query string) string {
	address, fragment, hasFragment := strings.Cut(address, "#")
	if query != "" {
		separator := "?"
		if strings.Contains(address, "?") {
			separator = "&"
		}
		address += separator + query
	}
	if hasFragment {
		address += "#" + fragment
	}
	var header strings.Builder
	for _, b := range []byte(address) {
		if b > ' ' && b < 0x7f {
			header.WriteByte(b)
		} else {
			header.WriteString(url.PathEscape(string([]byte{b})))
		}
	}

	return header.String()
}

// Whether one of patterns, in which * stands for any characters, matches the
// whole of path.
func isIgnored(path string, patterns []string) bool {
	return slices.ContainsFunc(patterns, func(pattern string) bool { return matches(pattern, path) })
}

func matches(pattern, path string) bool {
	parts := strings.Split(pattern, "*")
	first, last := parts[0], parts[len(parts)-1]
	if len(parts) == 1 {
		return pattern == path
	}
	rest, ok := strings.CutPrefix(path, first)
	if !ok {
		return false
	}
	for _, part := range parts[1 : len(parts)-1] {
		_, after, found := strings.Cut(rest, part)
		if !found {
			return false
		}
		rest = after
	}

	return strings.HasSuffix(rest, last)
}
