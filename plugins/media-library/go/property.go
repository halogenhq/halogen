package medialibrary

import (
	"cmp"
	"context"
	"fmt"
	"regexp"
	"slices"
	"strings"
	"sync"
	"unicode"

	"halogenhq.dev/halogen/i18n"
)

// role is what a property is to the image that it describes: a text of the
// application's own by default.
type role int

const (
	// It stands for an image that a reader doesn't see.
	alternativeText role = iota + 1
	// A View page shows it under the image.
	underImage
)

// roles are the roles of the fields' properties by their keys, and their
// places. An image entry makes its images of the field's JSON alone, which
// has the texts by their keys.
var roles sync.Map

type placedRole struct {
	role  role
	place int
}

func declare(properties []*MediaProperty) {
	for place, property := range properties {
		roles.Store(property.key, placedRole{property.role, place})
	}
}

// inPlace returns the keys of texts in the order that their fields declare
// them, each with its role.
func inPlace(texts map[string]any) []roleOfKey {
	keys := make([]roleOfKey, 0, len(texts))
	for key := range texts {
		held, _ := roles.Load(key)
		placed, _ := held.(placedRole)
		keys = append(keys, roleOfKey{key, placed})
	}
	slices.SortFunc(keys, func(a, b roleOfKey) int {
		return cmp.Or(cmp.Compare(a.place, b.place), strings.Compare(a.key, b.key))
	})

	return keys
}

type roleOfKey struct {
	key string
	placedRole
}

// MediaProperty is a text that a media carries, such as its credit. Spatie
// keeps it as the custom property of the same key:
//
//	medialibrary.NewMediaCollection[models.Meetup](collections.Photos()).Properties(
//		medialibrary.NewAlternativeText().Required(),
//		medialibrary.NewCaption(),
//		medialibrary.NewCredit(),
//		medialibrary.NewMediaProperty("licence"),
//	)
type MediaProperty struct {
	key          string
	label        i18n.Label
	helperText   *i18n.Label
	multiline    bool
	maxLength    int
	required     bool
	translatable bool
	role         role
}

// NewMediaProperty returns a text of your own under key, such as licence,
// which also gives the default label.
func NewMediaProperty(key string) *MediaProperty {
	words := []rune(strings.NewReplacer("_", " ", "-", " ").Replace(key))
	if len(words) > 0 {
		words[0] = unicode.ToUpper(words[0])
	}

	return &MediaProperty{key: key, label: i18n.LabelOf(string(words)), maxLength: 255}
}

// NewAlternativeText returns what an image shows, for a reader who doesn't
// see it. A decorative image has none. Its key is alt.
func NewAlternativeText() *MediaProperty {
	return &MediaProperty{key: "alt", label: i18n.LabelOf("Alternative text"), maxLength: 255, role: alternativeText}
}

// NewCaption returns a caption of several lines, under caption.
func NewCaption() *MediaProperty {
	return &MediaProperty{key: "caption", label: i18n.LabelOf("Caption"), multiline: true, maxLength: 1000, role: underImage}
}

// NewCredit returns who made the media, under credit.
func NewCredit() *MediaProperty {
	return &MediaProperty{key: "credit", label: i18n.LabelOf("Credit"), maxLength: 255, role: underImage}
}

// Key sets the key of the custom property, where the application keeps the
// text under another.
func (p *MediaProperty) Key(key string) *MediaProperty {
	p.key = key

	return p
}

// Label names the text, in the application's translations too.
func (p *MediaProperty) Label[T i18n.Words](label T) *MediaProperty {
	p.label = i18n.LabelOf(label)

	return p
}

// HelperText explains the text under its input.
func (p *MediaProperty) HelperText[T i18n.Words](text T) *MediaProperty {
	p.helperText = new(i18n.LabelOf(text))

	return p
}

// Multiline takes several lines.
func (p *MediaProperty) Multiline() *MediaProperty {
	p.multiline = true

	return p
}

// MaxLength takes at most characters, 255 by default and 1,000 for a caption.
func (p *MediaProperty) MaxLength(characters int) *MediaProperty {
	p.maxLength = characters

	return p
}

// Required refuses a save while a media lacks the text, one from before it
// too. A decorative image needs no alternative text.
func (p *MediaProperty) Required() *MediaProperty {
	p.required = true

	return p
}

// Translatable takes a text in each of the panel's content languages, each
// under its tag, as alt.en. Without content languages it takes one text. A
// required one needs the main language's.
func (p *MediaProperty) Translatable() *MediaProperty {
	p.translatable = true

	return p
}

// Spatie's own settings of a media's file and of a zip.
var reservedKeys = []string{"custom_headers", "zip_filename_prefix"}

var plainKey = regexp.MustCompile(`^[A-Za-z0-9_-]+$`)

// problemsOf returns what the keys of properties can't be.
func problemsOf(properties []*MediaProperty) []string {
	var problems []string
	seen := map[string]bool{}
	for _, property := range properties {
		if seen[property.key] {
			problems = append(problems, fmt.Sprintf("two properties have the key %q", property.key))
		}
		seen[property.key] = true
		if !plainKey.MatchString(property.key) {
			problems = append(problems, fmt.Sprintf("a property has the key %q: a key has letters, digits, dashes and underscores", property.key))
		}
		if slices.Contains(reservedKeys, property.key) {
			problems = append(problems, fmt.Sprintf("a property has the key %q, which Spatie reads for itself", property.key))
		}
	}

	return problems
}

// shown returns the text that stands for the image name, and the line under
// it, in the language of ctx.
func shown(ctx context.Context, name string, texts map[string]any, decorative *bool) (string, *string) {
	if decorative != nil && *decorative {
		name = ""
	}
	var lines []string
	for _, key := range inPlace(texts) {
		text := inReadersLanguage(ctx, texts[key.key])
		switch {
		case text == "":
		case key.role == alternativeText:
			name = text
		case key.role == underImage:
			lines = append(lines, text)
		}
	}
	if len(lines) == 0 {
		return name, nil
	}

	return name, new(strings.Join(lines, " · "))
}

func inReadersLanguage(ctx context.Context, text any) string {
	each, ok := text.(map[string]any)
	if !ok {
		return filled(text)
	}
	if own := filled(each[i18n.Locale(ctx)]); own != "" {
		return own
	}
	if plugin, err := settingsOf(ctx); err == nil {
		for _, locale := range plugin.contentLocales() {
			if text := filled(each[locale.Code]); text != "" {
				return text
			}
		}
	}

	return ""
}
