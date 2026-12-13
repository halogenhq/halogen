package form

import (
	"fmt"
	"regexp"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
)

// The patterns that the browser checks a value against for the text rules
// that have one, each over the whole value, as the server's rule reads it.
const (
	alphaPattern     = `^[\p{L}\p{M}]+$`
	alphaNumPattern  = `^[\p{L}\p{M}\p{N}]+$`
	alphaDashPattern = `^[\p{L}\p{M}\p{N}_\-]+$`
	// uuidPattern is a hyphenated UUID, which rule.UUID requires.
	uuidPattern     = `^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$`
	hexColorPattern = `^#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$`
)

// textRules is what a text field checks of its text, its length and its
// format, each rule with the pattern that the browser checks when it has
// one, which TextInput, Textarea and MarkdownEditor share. A field type
// embeds it over itself, F, which each setter returns.
type textRules[F any] struct {
	self      F
	maxLength int
	minLength int
	patterns  []string
	checks    []validation.Rule
	// textOnly names the setters whose rules read text, which a number's
	// column can't take.
	textOnly []string
	invalid  []error
}

// MaxLength limits the value to length characters, in the browser and in the
// panel's validation.
func (r *textRules[F]) MaxLength(length int) F {
	r.maxLength = length

	return r.self
}

// MinLength requires at least length characters, in the browser and in the
// panel's validation.
func (r *textRules[F]) MinLength(length int) F {
	r.minLength = length

	return r.self
}

// Length requires exactly length characters, as MinLength and MaxLength
// together do.
func (r *textRules[F]) Length(length int) F {
	r.minLength, r.maxLength = length, length

	return r.self
}

// Regex requires a value that pattern matches, in the browser and in the
// panel's validation, such as a slug's ^[a-z0-9]+(?:-[a-z0-9]+)*$. The
// browser checks the whole value against it, so anchor it for both to
// agree. A pattern that doesn't compile keeps the panel from booting.
func (r *textRules[F]) Regex(pattern string) F {
	if r.compiles(pattern) {
		r.add("Regex", rule.Regex(pattern), pattern)
	}

	return r.self
}

// NotRegex rejects a value that pattern matches, as Laravel's not_regex
// rule does. A pattern that doesn't compile keeps the panel from booting.
func (r *textRules[F]) NotRegex(pattern string) F {
	if r.compiles(pattern) {
		r.add("NotRegex", rule.NotRegex(pattern), "")
	}

	return r.self
}

// Alpha requires letters only, of any script, as Laravel's alpha rule
// does. The browser checks it too.
func (r *textRules[F]) Alpha() F {
	r.add("Alpha", rule.Alpha, alphaPattern)

	return r.self
}

// AlphaNum requires letters and digits only, of any script. The browser
// checks it too.
func (r *textRules[F]) AlphaNum() F {
	r.add("AlphaNum", rule.AlphaNum, alphaNumPattern)

	return r.self
}

// AlphaDash requires letters, digits, dashes and underscores only, of any
// script, such as a GitHub handle. The browser checks it too.
func (r *textRules[F]) AlphaDash() F {
	r.add("AlphaDash", rule.AlphaDash, alphaDashPattern)

	return r.self
}

// UUID requires a hyphenated UUID, such as
// 7c9e6679-7425-40de-944b-e07fc1f90ae7. The browser checks it too.
func (r *textRules[F]) UUID() F {
	r.add("UUID", rule.UUID, uuidPattern)

	return r.self
}

// StartsWith requires a value that starts with one of prefixes, as in
// StartsWith("https://", "rtmps://").
func (r *textRules[F]) StartsWith(prefixes ...string) F {
	r.add("StartsWith", rule.StartsWith(prefixes...), "")

	return r.self
}

// EndsWith requires a value that ends with one of suffixes.
func (r *textRules[F]) EndsWith(suffixes ...string) F {
	r.add("EndsWith", rule.EndsWith(suffixes...), "")

	return r.self
}

// DoesntStartWith rejects a value that starts with one of prefixes.
func (r *textRules[F]) DoesntStartWith(prefixes ...string) F {
	r.add("DoesntStartWith", rule.DoesntStartWith(prefixes...), "")

	return r.self
}

// DoesntEndWith rejects a value that ends with one of suffixes.
func (r *textRules[F]) DoesntEndWith(suffixes ...string) F {
	r.add("DoesntEndWith", rule.DoesntEndWith(suffixes...), "")

	return r.self
}

// ASCII requires ASCII characters only.
func (r *textRules[F]) ASCII() F {
	r.add("ASCII", rule.ASCII, "")

	return r.self
}

// ULID requires a ULID, such as 01ARZ3NDEKTSV4RRFFQ69G5FAV.
func (r *textRules[F]) ULID() F {
	r.add("ULID", rule.ULID, "")

	return r.self
}

// MACAddress requires a MAC address, such as 00:1A:2B:3C:4D:5E.
func (r *textRules[F]) MACAddress() F {
	r.add("MACAddress", rule.MACAddress, "")

	return r.self
}

// IP requires an IPv4 or IPv6 address, without a zone.
func (r *textRules[F]) IP() F {
	r.add("IP", rule.IP, "")

	return r.self
}

// IPv4 requires an IPv4 address.
func (r *textRules[F]) IPv4() F {
	r.add("IPv4", rule.IPv4, "")

	return r.self
}

// IPv6 requires an IPv6 address, without a zone.
func (r *textRules[F]) IPv6() F {
	r.add("IPv6", rule.IPv6, "")

	return r.self
}

// JSON requires valid JSON text.
func (r *textRules[F]) JSON() F {
	r.add("JSON", rule.JSON, "")

	return r.self
}

// HexColor requires a color such as #f59e0b: a # and 3, 4, 6 or 8
// hexadecimal digits. The browser checks it too.
func (r *textRules[F]) HexColor() F {
	r.add("HexColor", rule.HexColor, hexColorPattern)

	return r.self
}

// OneOf allows only one of values, as Laravel's in rule does. A Select
// checks its options without it.
func (r *textRules[F]) OneOf(values ...string) F {
	r.checks = append(r.checks, rule.In(values...))

	return r.self
}

// NotOneOf rejects each of values, as Laravel's not_in rule does.
func (r *textRules[F]) NotOneOf(values ...string) F {
	r.checks = append(r.checks, rule.NotIn(values...))

	return r.self
}

// add adds check, the rule of setter, with the browser's pattern of it, if
// any.
func (r *textRules[F]) add(setter string, check validation.Rule, pattern string) {
	r.checks = append(r.checks, check)
	if pattern != "" {
		r.patterns = append(r.patterns, pattern)
	}
	r.textOnly = append(r.textOnly, setter)
}

// compiles reports whether pattern compiles, and keeps the problem when it
// doesn't.
func (r *textRules[F]) compiles(pattern string) bool {
	if _, err := regexp.Compile(pattern); err != nil {
		r.invalid = append(r.invalid, fmt.Errorf("the pattern %q doesn't compile: %w", pattern, err))
		return false
	}

	return true
}

// lengthRules returns the rules of the field's length.
func (r *textRules[F]) lengthRules() []validation.Rule {
	var own []validation.Rule
	if r.minLength > 0 {
		own = append(own, rule.Min(r.minLength))
	}
	if r.maxLength > 0 {
		own = append(own, rule.Max(r.maxLength))
	}

	return own
}

// pattern returns the browser's pattern of the field's rules: theirs when
// one has one, or else one that matches a value that matches all of theirs,
// or nil.
func (r *textRules[F]) pattern() *string {
	switch len(r.patterns) {
	case 0:
		return nil
	case 1:
		return new(r.patterns[0])
	}
	var all strings.Builder
	for _, pattern := range r.patterns {
		all.WriteString("(?=(?:" + pattern + ")$)")
	}
	all.WriteString(".*")

	return new(all.String())
}

// lengths returns the bounds of the field's length that the schema carries,
// nil for none.
func (r *textRules[F]) lengths() (minimum, maximum *int64) {
	if r.minLength > 0 {
		minimum = new(int64(r.minLength))
	}
	if r.maxLength > 0 {
		maximum = new(int64(r.maxLength))
	}

	return minimum, maximum
}
