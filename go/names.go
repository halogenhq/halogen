package halogen

import (
	"context"
	"strings"
	"unicode"

	pluralize "github.com/gertd/go-pluralize"

	"halogenhq.dev/halogen/i18n"
)

// The contract's naming rule (contract/README.md, "Wire IDs"): how a
// resource's slug and labels, an action's ID, a widget's name and a page's
// or a cluster's slug and title derive from the name that the host declares,
// the same in every language. conformance/vectors/names.json holds the cases
// that every language passes. The declared name is the one a declaration
// states, never a type's package path.

// plurals is the plural of the npm package pluralize's English rules, which
// gertd/go-pluralize ports as pluralizer 0.6 does for Rust.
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

// Labels are a resource's slug and the labels that name its records, which
// derive from its model's declared name by the contract's naming rule unless
// the resource declares them. A label that a catalog gives holds its en
// message, and In reads it in a request's locale.
type Labels struct {
	// Slug is the resource's URL segment and ID: "blog-posts".
	Slug string
	// ModelLabel names one record: "blog post".
	ModelLabel string
	// PluralModelLabel names several: "blog posts".
	PluralModelLabel string
	// NavigationLabel is the sidebar's: "Blog Posts".
	NavigationLabel string

	catalog labelCatalog
}

// labelCatalog is the catalog's labels among a resource's labels.
type labelCatalog struct {
	model, plural, navigation *i18n.Label
}

// In returns the labels in the locale of ctx, such as a request's: a label
// that a catalog gives reads in it, and words stay as they are.
func (l Labels) In(ctx context.Context) Labels {
	for text, label := range map[*string]*i18n.Label{&l.ModelLabel: l.catalog.model, &l.PluralModelLabel: l.catalog.plural, &l.NavigationLabel: l.catalog.navigation} {
		if label != nil {
			*text = label.Message(ctx)
		}
	}

	return l
}

// wordsOf returns words as a label shows at boot, its message in en for a
// catalog's label, with the label that a request reads in its locale.
func wordsOf[T i18n.Words](words T) (string, *i18n.Label) {
	if label, ok := any(words).(i18n.Label); ok {
		return label.Message(context.Background()), &label
	}

	return any(words).(string), nil
}

// NewLabels returns the slug and labels that a model named name derives:
// HTTPLogEntry gives "http-log-entries", "http log entry", "http log entries"
// and "Http Log Entries".
func NewLabels(name string) Labels {
	model := strings.Join(Words(name), " ")
	plural := Plural(model)

	return Labels{
		Slug:             Plural(Kebab(name)),
		ModelLabel:       model,
		PluralModelLabel: plural,
		NavigationLabel:  Title(plural),
	}
}
