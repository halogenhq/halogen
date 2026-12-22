// Package names is the contract's naming rule (contract/README.md, "Wire
// IDs"): how a resource's slug and labels, an action's ID, a widget's name
// and a page's or a cluster's slug and title derive from the name that the
// host declares, the same in every language, and the path segments that a
// panel keeps for its own routes. conformance/vectors/names.json holds the
// cases that every language passes. The declared name is the one a
// declaration states, never a type's package path.
package names

import (
	"slices"
	"strings"
	"unicode"

	pluralize "github.com/gertd/go-pluralize"
)

// gertd/go-pluralize ports the npm package pluralize's English rules, as pluralizer 0.6 does for Rust.
var plurals = pluralize.NewClient()

// Words returns the words of a declared name: each run of letters and
// digits, split before a capital that follows a lowercase letter or a digit,
// and before the last capital of a run of capitals when a lowercase letter
// follows it, each in lowercase. HttpLog and HTTPLog are both "http log", and
// OAuthClient is "o auth client".
func Words(name string) []string {
	runes := []rune(name)
	var words []string
	var word []rune
	for i, c := range runes {
		if !unicode.IsLetter(c) && !unicode.IsNumber(c) {
			if len(word) > 0 {
				words = append(words, string(word))
				word = nil
			}
			continue
		}
		if unicode.IsUpper(c) && len(word) > 0 {
			previous := runes[i-1]
			startsWord := unicode.IsLower(previous) || unicode.IsNumber(previous) ||
				unicode.IsUpper(previous) && i+1 < len(runes) && unicode.IsLower(runes[i+1])
			if startsWord {
				words = append(words, string(word))
				word = nil
			}
		}
		word = append(word, []rune(strings.ToLower(string(c)))...)
	}
	if len(word) > 0 {
		words = append(words, string(word))
	}

	return words
}

// Kebab returns a declared name in kebab case, its [Words] joined by dashes:
// an action's ID, a widget's name, and a page's or a cluster's slug.
// PublishSelected is "publish-selected".
func Kebab(name string) string {
	return strings.Join(Words(name), "-")
}

// Headline returns a declared name as a title, its [Words] each with a capital
// first: a page's or a cluster's title. SiteSettings is "Site Settings".
func Headline(name string) string {
	return Title(strings.Join(Words(name), " "))
}

// Plural returns text with its last word in the plural, keeping an
// uncountable word as it is: "blog-post" is "blog-posts", "staff member" is
// "staff members", and "media" stays "media". A word ends at a space or a
// dash.
func Plural(text string) string {
	start := strings.LastIndexAny(text, " -") + 1
	stem, word := text[:start], text[start:]
	if word == "" {
		return text
	}

	return stem + plurals.Plural(word)
}

// Title returns text with the first letter of each word as a capital and the
// rest as they are, a word starting after a character that is neither a
// letter, a digit nor an apostrophe: a resource's navigation label. "blog
// posts" is "Blog Posts".
func Title(text string) string {
	var title strings.Builder
	title.Grow(len(text))
	startsWord := true
	for _, c := range text {
		if startsWord {
			title.WriteString(strings.ToUpper(string(c)))
		} else {
			title.WriteRune(c)
		}
		startsWord = !unicode.IsLetter(c) && !unicode.IsNumber(c) && c != '\'' && c != '’'
	}

	return title.String()
}

// IsKebab reports whether id is in kebab case, as every wire ID is: words of
// lowercase ASCII letters and digits joined by single dashes, such as
// "blog-posts" or "top10-posts".
func IsKebab(id string) bool {
	if id == "" {
		return false
	}
	for word := range strings.SplitSeq(id, "-") {
		if word == "" {
			return false
		}
		for _, b := range []byte(word) {
			if (b < 'a' || b > 'z') && (b < '0' || b > '9') {
				return false
			}
		}
	}

	return true
}

// Labels are the slug and labels that a model's declared name derives.
type Labels struct {
	// Slug is the resource's URL segment and ID: "blog-posts".
	Slug string
	// Model names one record: "blog post".
	Model string
	// Plural names several: "blog posts".
	Plural string
	// Navigation is the sidebar's: "Blog Posts".
	Navigation string
}

// LabelsOf returns the slug and labels that a model named name derives:
// HTTPLogEntry gives "http-log-entries", "http log entry", "http log entries"
// and "Http Log Entries".
func LabelsOf(name string) Labels {
	model := strings.Join(Words(name), " ")
	plural := Plural(model)

	return Labels{Slug: Plural(Kebab(name)), Model: model, Plural: plural, Navigation: Title(plural)}
}

// The first segments of the paths that every panel takes, the same as the Rust implementation's, beside the account pages'
// paths and the Activity page's, which the panel's settings decide. The assistant's two routes come in a patch, which
// can't take a slug that a resource may have.
var reserved = []string{
	"api", "logout", "auth", "email-change", "impersonation", "uploads", "verify-email", "password",
	"confirm-password", "database-notifications", "multi-factor-authentication", "queued-runs",
	"global-search", "mcp", "oauth", "access-tokens", "ai-clients", "locale", "lang",
	"broadcasting", "user-menu", "tenant-menu", "csp-reports", "ready", "assistant", "screens",
}

// What a panel with tenants takes at its root beside them, where a tenant's slug would stand: the page that registers
// a tenant, the account pages' default paths and the web app's manifest.
var tenantRoot = []string{"new", "login", "register", "forgot-password", "reset-password", "manifest.webmanifest"}

// IsReserved reports whether segment, in any case, is the first segment of
// one of the paths that every panel takes.
func IsReserved(segment string) bool {
	return slices.ContainsFunc(reserved, func(path string) bool { return strings.EqualFold(path, segment) })
}

// IsReservedTenantSlug reports whether slug, in any case, is the first
// segment of one of the paths of a panel with tenants, where a tenant's slug
// would stand.
func IsReservedTenantSlug(slug string) bool {
	return IsReserved(slug) || slices.ContainsFunc(tenantRoot, func(path string) bool { return strings.EqualFold(path, slug) })
}

// The second segments of a record's own paths, which a nested resource or a record page would answer in their place.
var recordSegments = []string{
	"create", "edit", "action-modal", "expansion", "record-view", "peek", "columns", "fields", "actions", "action-downloads",
	"relations", "discussion", "activity", "access-tokens", "ai-clients",
}

// IsRecordSegment reports whether segment is the second segment of one of a
// record's own paths.
func IsRecordSegment(segment string) bool {
	return slices.Contains(recordSegments, segment)
}

// RegisteredSlug returns the slug that a nested resource registers, from the
// path of one of its writes, which names the parent's key too.
func RegisteredSlug(path string) string {
	return path[strings.LastIndexByte(path, '/')+1:]
}
