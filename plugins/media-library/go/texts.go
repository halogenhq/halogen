package medialibrary

import (
	"context"
	"maps"
	"strings"
	"unicode/utf8"

	spatie "github.com/spatie/laravel-medialibrary-go"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
)

const mediaTextsComponent = "MediaTexts"

// sentTexts are the texts that a write gives a media. It keeps those that it
// leaves out.
type sentTexts struct {
	properties map[string]any
	decorative *bool
}

func (s sentTexts) isDecorative() bool { return s.decorative != nil && *s.decorative }

// mediaTexts are the declared properties over a media's custom properties.
// One that the application keeps in another shape than a text is left alone.
type mediaTexts struct {
	properties []*MediaProperty
	// The panel's content languages, the main one first.
	locales []halogen.ContentLocale
}

func (t mediaTexts) isEmpty() bool { return len(t.properties) == 0 }

// of returns what a user may edit of a media whose custom properties are
// stored, as an item of the field has it.
func (t mediaTexts) of(stored map[string]any, mimeType string) (map[string]any, *bool) {
	var decorative *bool
	texts := map[string]any{}
	for _, property := range t.editable(stored, mimeType) {
		value := stored[property.key]
		if t.hasLanguages(property) {
			each := map[string]any{}
			for at, text := range t.each(value) {
				each[t.locales[at].Code] = orNull(text)
			}
			texts[property.key] = each
		} else {
			texts[property.key] = orNull(filled(value))
		}
		if property.role == alternativeText {
			decorative = new(isDecorative(property, value))
		}
	}
	if len(texts) == 0 {
		return nil, nil
	}

	return texts, decorative
}

// apply returns the custom properties stored with the sent texts.
func (t mediaTexts) apply(stored map[string]any, mimeType string, sent sentTexts) map[string]any {
	after := map[string]any{}
	maps.Copy(after, stored)
	for _, property := range t.editable(stored, mimeType) {
		if property.role == alternativeText && sent.isDecorative() {
			after[property.key] = ""
			continue
		}
		text, isSent := sent.properties[property.key]
		isForgotten := sent.decorative != nil && !*sent.decorative && isDecorative(property, after[property.key])
		if !isSent && !isForgotten {
			continue
		}
		// A text that is gone takes its key along, since an empty alternative
		// text says that the image is decorative.
		delete(after, property.key)
		if t.hasLanguages(property) {
			if texts := t.merged(stored[property.key], text); len(texts) > 0 {
				after[property.key] = texts
			}
		} else if text := strings.TrimSpace(filled(text)); text != "" {
			after[property.key] = text
		}
	}

	return after
}

// problem returns what is wrong with the texts that the media name would
// have, or nothing.
func (t mediaTexts) problem(ctx context.Context, stored map[string]any, mimeType string, sent sentTexts, name string) string {
	editable := t.editable(stored, mimeType)
	isBroken := false
	for _, text := range sent.properties {
		isBroken = isBroken || !isText(text) && !isTranslated(text)
	}
	for _, property := range editable {
		text := sent.properties[property.key]
		_, hasSeveral := text.(map[string]any)
		isBroken = isBroken || text != nil && hasSeveral != t.hasLanguages(property)
	}
	if isBroken {
		return lang.Get(ctx, "The media's texts aren't valid.")
	}
	after := t.apply(stored, mimeType, sent)
	for _, property := range editable {
		value := after[property.key]
		texts, before := t.labeled(ctx, property, value), t.labeled(ctx, property, stored[property.key])
		if property.required && texts[0].text == "" && !isDecorative(property, value) {
			return lang.Get(ctx, ":property of :name is required.", "property", texts[0].label, "name", name)
		}
		for at, one := range texts {
			// A longer text of the application's own stays as long as nobody changes it.
			if one.text != before[at].text && utf8.RuneCountInString(one.text) > property.maxLength {
				return lang.Get(ctx, ":property of :name is longer than :count characters.", "property", one.label, "name", name, "count", property.maxLength)
			}
		}
	}

	return ""
}

// changed returns the texts of stored that other doesn't have, in words.
func (t mediaTexts) changed(ctx context.Context, stored, other map[string]any, mimeType string) []string {
	var words []string
	for _, property := range t.editable(stored, mimeType) {
		value, was := stored[property.key], other[property.key]
		if isDecorative(property, value) && !isDecorative(property, was) {
			words = append(words, property.label.Message(ctx)+": "+lang.Get(ctx, "Decorative image"))
		}
		before := t.labeled(ctx, property, was)
		for at, one := range t.labeled(ctx, property, value) {
			if one.text != "" && one.text != before[at].text {
				words = append(words, one.label+": "+one.text)
			}
		}
	}

	return words
}

// describes reports whether the image has an alternative text in every
// language or is decorative, and nil for another file.
func (t mediaTexts) describes(stored map[string]any, mimeType string) *bool {
	property := t.alternativeText()
	if property == nil || !isImageType(mimeType) {
		return nil
	}
	value := stored[property.key]
	if value == nil || !t.hasLanguages(property) || value == "" {
		return new(value != nil)
	}
	each, _ := value.(map[string]any)
	for _, locale := range t.locales {
		if each[locale.Code] == nil {
			return new(false)
		}
	}

	return new(true)
}

type mediaQuery = model.Builder[spatie.Media]

// narrow keeps the images with an alternative text, among them the
// decorative ones, or those that lack one in any language.
func (t mediaTexts) narrow(media *mediaQuery, isDescribed bool) *mediaQuery {
	property := t.alternativeText()
	if property == nil {
		return media
	}
	path := "custom_properties->" + property.key
	hasLanguages := t.hasLanguages(property)
	media = media.WhereLike("mime_type", "image/%", true)
	if isDescribed {
		media = media.WhereNotNull(path)
		if !hasLanguages {
			return media
		}

		return media.WhereGroup(func(q *mediaQuery) *mediaQuery {
			return q.WhereEq(path, "").OrWhereGroup(func(q *mediaQuery) *mediaQuery {
				for _, locale := range t.locales {
					q = q.WhereNotNull(path + "->" + locale.Code)
				}

				return q
			})
		})
	}

	return media.WhereGroup(func(q *mediaQuery) *mediaQuery {
		q = q.WhereNull(path)
		if !hasLanguages {
			return q
		}

		return q.OrWhereGroup(func(q *mediaQuery) *mediaQuery {
			return q.Where(path, "!=", "").WhereGroup(func(q *mediaQuery) *mediaQuery {
				for _, locale := range t.locales {
					q = q.OrWhereGroup(func(q *mediaQuery) *mediaQuery { return q.WhereNull(path + "->" + locale.Code) })
				}

				return q
			})
		})
	})
}

// paths returns where a media's row holds each text.
func (t mediaTexts) paths() []string {
	var paths []string
	for _, property := range t.properties {
		path := "custom_properties->" + property.key
		if !t.hasLanguages(property) {
			paths = append(paths, path)
			continue
		}
		for _, locale := range t.locales {
			paths = append(paths, path+"->"+locale.Code)
		}
	}

	return paths
}

func (t mediaTexts) alternativeText() *MediaProperty {
	for _, property := range t.properties {
		if property.role == alternativeText {
			return property
		}
	}

	return nil
}

func (t mediaTexts) hasLanguages(property *MediaProperty) bool {
	return property.translatable && len(t.locales) > 0
}

func (t mediaTexts) editable(stored map[string]any, mimeType string) []*MediaProperty {
	var editable []*MediaProperty
	for _, property := range t.properties {
		value := stored[property.key]
		if (property.role != alternativeText || isImageType(mimeType)) && (isText(value) || t.hasLanguages(property) && isTranslated(value)) {
			editable = append(editable, property)
		}
	}

	return editable
}

// each returns the text of each language, where one from before the property
// had several is the main language's.
func (t mediaTexts) each(value any) []string {
	texts := make([]string, len(t.locales))
	several, ok := value.(map[string]any)
	if !ok {
		texts[0] = filled(value)
		return texts
	}
	for at, locale := range t.locales {
		texts[at] = filled(several[locale.Code])
	}

	return texts
}

// merged returns the texts of value with the sent ones, and with those of
// languages that the panel doesn't have.
func (t mediaTexts) merged(value, sent any) map[string]any {
	texts := map[string]any{}
	if several, ok := value.(map[string]any); ok {
		maps.Copy(texts, several)
	} else {
		texts[t.locales[0].Code] = value
	}
	several, _ := sent.(map[string]any)
	for _, locale := range t.locales {
		if text, ok := several[locale.Code]; ok {
			texts[locale.Code] = strings.TrimSpace(filled(text))
		}
	}
	maps.DeleteFunc(texts, func(_ string, text any) bool { return filled(text) == "" })

	return texts
}

type labeledText struct{ label, text string }

// labeled returns each text by its label, which names the language of one
// that has several.
func (t mediaTexts) labeled(ctx context.Context, property *MediaProperty, value any) []labeledText {
	label := property.label.Message(ctx)
	if !t.hasLanguages(property) {
		return []labeledText{{label, filled(value)}}
	}
	texts := make([]labeledText, len(t.locales))
	for at, text := range t.each(value) {
		texts[at] = labeledText{label + " (" + t.locales[at].Label.Message(ctx) + ")", text}
	}

	return texts
}

// isText reports whether the custom property is a text, or none yet.
func isText(value any) bool {
	_, ok := value.(string)

	return ok || value == nil
}

func isTranslated(value any) bool {
	texts, ok := value.(map[string]any)
	for _, text := range texts {
		ok = ok && isText(text)
	}

	return ok
}

func isDecorative(property *MediaProperty, value any) bool {
	return property.role == alternativeText && value == ""
}

func filled(value any) string {
	text, _ := value.(string)

	return text
}

func orNull(text string) any {
	if text == "" {
		return nil
	}

	return text
}

// MediaTextsValue is the texts of a media as its form has them. A save reads
// its properties and whether the image is decorative.
type MediaTextsValue struct {
	// MIMEType is the media's MIME type.
	MIMEType string `json:"mimeType,omitzero"`
	// Properties are the texts of the media by their keys, each a string, or
	// a map of them by the tags of the content languages. One that a write
	// leaves out stays, and null removes one.
	Properties map[string]any `json:"properties,omitzero"`
	// Decorative is whether the image needs no alternative text.
	Decorative *bool `json:"decorative,omitzero"`
}

func textsValue(m spatie.Media, texts mediaTexts) MediaTextsValue {
	properties, decorative := texts.of(m.CustomProperties, m.MIMEType)

	return MediaTextsValue{MIMEType: m.MIMEType, Properties: properties, Decorative: decorative}
}

// MediaTextsProps is what the MediaTexts element receives as props, which
// resources/js/halogen/media-texts.schema.json describes.
type MediaTextsProps struct {
	// Properties are the texts that the user gives the media, in their order.
	Properties []MediaPropertyProps `json:"properties"`
	// Languages are the languages of a text that has several, the main one
	// first.
	Languages []MediaLanguage `json:"languages"`
	// Labels are the field's words.
	Labels MediaTextsLabels `json:"labels"`
}

func textsProps(texts mediaTexts) MediaTextsProps {
	return MediaTextsProps{Properties: texts.props(), Languages: texts.languages(), Labels: MediaTextsLabels{
		Decorative:     i18n.LabelOf("Decorative image"),
		DecorativeHelp: i18n.LabelOf("A screen reader skips it."),
		NotEditable:    i18n.LabelOf("The application keeps this text in another form, so it can't be edited here."),
	}}
}

// MediaPropertyProps is a field of a media's texts, as the element receives
// it.
type MediaPropertyProps struct {
	// Key is the custom property's key.
	Key string `json:"key"`
	// Label is the text's name.
	Label i18n.Label `json:"label"`
	// HelperText is what the field says under its input.
	HelperText *i18n.Label `json:"helperText"`
	// Multiline is whether it takes several lines.
	Multiline bool `json:"multiline"`
	// MaxLength is the longest text, in characters.
	MaxLength int `json:"maxLength"`
	// Required is whether a save asks for it.
	Required bool `json:"required"`
	// Translatable is whether it has a text in each of the languages.
	Translatable bool `json:"translatable"`
	// Decorative is whether it is the alternative text, which a decorative
	// image goes without.
	Decorative bool `json:"decorative"`
}

func (t mediaTexts) props() []MediaPropertyProps {
	props := make([]MediaPropertyProps, len(t.properties))
	for at, property := range t.properties {
		props[at] = MediaPropertyProps{
			Key: property.key, Label: property.label, HelperText: property.helperText,
			Multiline: property.multiline, MaxLength: property.maxLength, Required: property.required,
			Translatable: t.hasLanguages(property), Decorative: property.role == alternativeText,
		}
	}

	return props
}

// MediaLanguage is a content language of the panel, as the element receives
// it.
type MediaLanguage struct {
	// Code is its tag, such as en.
	Code string `json:"code"`
	// Label is its name.
	Label i18n.Label `json:"label"`
}

func (t mediaTexts) languages() []MediaLanguage {
	languages := []MediaLanguage{}
	for _, property := range t.properties {
		if !t.hasLanguages(property) {
			continue
		}
		for _, locale := range t.locales {
			languages = append(languages, MediaLanguage(locale))
		}

		return languages
	}

	return languages
}

// MediaTextsLabels are the words of the texts' form.
type MediaTextsLabels struct {
	Decorative     i18n.Label `json:"decorative"`
	DecorativeHelp i18n.Label `json:"decorativeHelp"`
	NotEditable    i18n.Label `json:"notEditable"`
}
