package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// TranslationDriver reads and writes a translatable field's column, a JSON
// object from content locale to value. A plugin implements it over its
// translations package and gives it to the panel's TranslationDriver, so
// that Halogen names no package. Each method takes its locale, since Laravel
// for Go keeps none of its own.
type TranslationDriver interface {
	// IsTranslatable reports whether column of model, a zero record of the
	// resource's model, holds translations, which the panel asks of each
	// translatable field when it boots.
	IsTranslatable(model any, column string) bool
	// GetTranslation returns what translations holds in locale, or with
	// fallback in the locale that the package falls back to, with the locale
	// that holds it, and false when neither holds a value.
	GetTranslation(ctx context.Context, translations map[string]any, locale string, fallback bool) (value any, from string, ok bool, err error)
	// SetTranslation sets locale's value in translations to value.
	SetTranslation(ctx context.Context, translations map[string]any, locale string, value any) error
	// ForgetTranslation removes locale's value from translations.
	ForgetTranslation(ctx context.Context, translations map[string]any, locale string) error
	// FallbackLocale returns the locale that a read with the fallback falls
	// back to, which a list's search looks in beside the shown one, or ""
	// when reads don't fall back.
	FallbackLocale() string
}

type contentLocale struct {
	code     string
	label    string
	labelKey *i18n.Label
}

// ContentLocale adds locale, a BCP 47 tag such as vi, to the content
// locales that a translatable field keeps a value in, after those that came
// before it, labelled for the switcher at the top of the form with words or
// a catalog's label, which reads in the reader's language: an editor may
// write Vietnamese in an English panel. The first is the one whose value an
// expression reads, and the one that a required field needs unless it names
// others. A form starts in the reader's own locale when the panel lists it,
// else in the first:
//
//	panel.ContentLocale("en", "English").ContentLocale("vi", forge.Label(Vietnamese))
//
// The panel fails to boot when a locale isn't a BCP 47 tag, is named twice
// or has no label, and when a form has a translatable field and the panel
// names no content locale.
func (p *Panel[U]) ContentLocale[T i18n.Words](locale string, label T) *Panel[U] {
	words, key := messages.WordsOf(label)
	p.engine.languages.contentLocales = append(p.engine.languages.contentLocales, contentLocale{code: locale, label: words, labelKey: key})

	return p
}

// TranslationDriver reads and writes the values of the panel's translatable
// fields through driver, which a translations plugin gives over its package.
// The panel fails to boot when a form has a translatable field and the panel
// has no driver, and when the driver doesn't translate a translatable
// field's column.
func (p *Panel[U]) TranslationDriver(driver TranslationDriver) *Panel[U] {
	p.engine.checks.sets("TranslationDriver")
	p.engine.languages.translationDriver = driver

	return p
}

// The content locales as the request on ctx reads them: each labelled in its locale, and the one that a form shows first,
// the request's own locale when the panel lists it, else its language's, else the first.
func (l *languages) contentLocalesIn(ctx context.Context) schema.FormLocales {
	locales := schema.FormLocales{Available: make([]schema.ContentLocale, len(l.contentLocales))}
	codes := make([]string, len(l.contentLocales))
	for i, locale := range l.contentLocales {
		label := locale.label
		if locale.labelKey != nil {
			label = locale.labelKey.Message(ctx)
		}
		locales.Available[i] = schema.ContentLocale{Code: locale.code, Label: label}
		codes[i] = locale.code
	}
	locales.Active = activeLocale(codes, i18n.Locale(ctx))

	return locales
}

func activeLocale(codes []string, locale string) string {
	language := func(tag string) string {
		before, _, _ := strings.Cut(strings.ReplaceAll(tag, "_", "-"), "-")
		return strings.ToLower(before)
	}
	if i := slices.IndexFunc(codes, func(code string) bool { return strings.EqualFold(code, locale) }); i >= 0 {
		return codes[i]
	}
	if i := slices.IndexFunc(codes, func(code string) bool { return language(code) == language(locale) }); i >= 0 {
		return codes[i]
	}
	if len(codes) > 0 {
		return codes[0]
	}

	return ""
}

// forms returns ctx with what the panel sets for every form: its form defaults, and its content locales in the request's
// locale, with the one that query, the request's query string, asks its tables and infolists to show with ?locale=,
// else the one that a form shows first, and the driver that reads their values.
func (p *panel) forms(ctx context.Context, query string) context.Context {
	locales := p.languages.contentLocalesIn(ctx)
	ctx = bind.WithContentLocales(bind.WithFormDefaults(ctx, p.formDefaults), locales)
	if len(locales.Available) == 0 {
		return ctx
	}
	values, _ := url.ParseQuery(query)
	shown := locales.Active
	asked := values.Get("locale")
	if i := slices.IndexFunc(locales.Available, func(locale schema.ContentLocale) bool { return strings.EqualFold(locale.Code, asked) }); i >= 0 {
		shown = locales.Available[i].Code
	}
	ctx = bind.WithShownContentLocale(ctx, shown)
	if p.languages.translationDriver != nil {
		ctx = bind.WithTranslations(ctx, p.languages.translationDriver)
	}

	return ctx
}

func (p *panel) translationProblems(booted map[*resource]bool) []error {
	var problems []error
	locales := p.languages.contentLocales
	for i, locale := range locales {
		if err := localize.CheckTag(locale.code); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's content locales: %w", p.id, err))
		}
		if slices.ContainsFunc(locales[:i], func(other contentLocale) bool { return strings.EqualFold(other.code, locale.code) }) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel names the content locale %s twice: name each once", p.id, locale.code))
		}
		if locale.labelKey == nil && strings.TrimSpace(locale.label) == "" {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's content locale %s has no label: name it, as ContentLocale(%q, \"English\")", p.id, locale.code, locale.code))
		}
	}
	driver := p.languages.translationDriver
	for _, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		for _, translated := range resource.translated() {
			owner := fmt.Sprintf("the %s panel's %s resource's %s %s", p.id, resource.Labels().Slug, translated.column, translated.part)
			switch {
			case len(locales) == 0:
				problems = append(problems, fmt.Errorf("halogen: %s is Translatable, and the panel names no content locale: name each with ContentLocale(\"en\", \"English\")", owner))
			case driver == nil:
				problems = append(problems, fmt.Errorf("halogen: %s is Translatable, and the panel has no translation driver to read and write its values: install a translations plugin, or give one with TranslationDriver", owner))
			case !driver.IsTranslatable(resource.model.New(), translated.column):
				problems = append(problems, fmt.Errorf("halogen: %s is Translatable, and the panel's translation driver doesn't translate the column: declare it among the model's translatable columns", owner))
			}
			for _, required := range translated.required {
				if !slices.ContainsFunc(locales, func(locale contentLocale) bool { return locale.code == required }) {
					problems = append(problems, fmt.Errorf("halogen: %s requires a value in %s, which isn't one of the panel's content locales: add it with ContentLocale(%q, ...)", owner, required, required))
				}
			}
		}
	}

	return problems
}

// A translatable field, column, entry or filter of a resource, which the boot checks.
type translatedPart struct {
	part, column string
	required     []string
}

func (r *resource) translated() []translatedPart {
	var parts []translatedPart
	for _, input := range r.inputs {
		if input.Translatable {
			parts = append(parts, translatedPart{part: "field", column: input.Field.Column, required: input.RequiredLocales})
		}
	}
	for _, column := range r.list.Translatable {
		parts = append(parts, translatedPart{part: "column", column: column})
	}
	for _, filter := range r.list.Filters {
		if filter.Locales {
			parts = append(parts, translatedPart{part: "filter", column: filter.Column})
		}
	}
	if r.entries.infolist != nil {
		for _, entry := range r.entries.infolist.Translatable() {
			parts = append(parts, translatedPart{part: "entry", column: entry})
		}
	}

	return parts
}

// An edit sends the locales that it changes: those that its map leaves out keep the record's values, so that the required
// ones pass and the write keeps them.
func fillTranslations(inputs []bind.Input, values map[string]jsontext.Value, stored schema.ResourceRecord) (map[string]jsontext.Value, error) {
	columns := bind.Translatable(inputs)
	if len(columns) == 0 || stored == nil {
		return values, nil
	}
	filled := make(map[string]jsontext.Value, len(values))
	for name, value := range values {
		filled[name] = value
	}
	for _, column := range columns {
		sent, kept := map[string]any{}, map[string]any{}
		if value, ok := values[column]; !ok || value.Kind() != '{' || json.Unmarshal(value, &sent) != nil {
			continue
		}
		if value := stored[column]; value.Kind() != '{' || json.Unmarshal(value, &kept) != nil {
			continue
		}
		for locale, value := range kept {
			if _, ok := sent[locale]; !ok {
				sent[locale] = value
			}
		}
		encoded, err := json.Marshal(sent)
		if err != nil {
			return nil, err
		}
		filled[column] = encoded
	}

	return filled, nil
}

// writeTranslations sets each translatable column that the write takes over what stored holds, through driver: the value
// of each content locale, a blank one removing the locale, and the locales that the panel doesn't list as they are.
func writeTranslations(ctx context.Context, driver TranslationDriver, inputs []bind.Input, written []int, wire reflect.Value, stored schema.ResourceRecord) error {
	codes := bind.ContentLocaleCodes(ctx)
	for _, i := range written {
		input := inputs[i]
		if !input.Translatable {
			continue
		}
		if driver == nil {
			return fmt.Errorf("halogen: the %s field is translatable, and the panel has no TranslationDriver", input.Field.Column)
		}
		value := wire.Elem().Field(i)
		sent, err := decodedMap(value.Interface())
		if err != nil {
			return err
		}
		translations := map[string]any{}
		if stored != nil && stored[input.Field.Column].Kind() == '{' {
			if err := json.Unmarshal(stored[input.Field.Column], &translations); err != nil {
				return err
			}
		}
		for _, locale := range codes {
			value, ok := sent[locale]
			switch {
			case !ok:
			case isBlank(value):
				if err := driver.ForgetTranslation(ctx, translations, locale); err != nil {
					return err
				}
			default:
				if err := driver.SetTranslation(ctx, translations, locale, value); err != nil {
					return err
				}
			}
		}
		encoded, err := json.Marshal(translations)
		if err != nil {
			return err
		}
		// Unmarshal merges into a map that the field holds, which would keep a forgotten locale.
		value.SetZero()
		if err := json.Unmarshal(encoded, value.Addr().Interface()); err != nil {
			return fmt.Errorf("halogen: the %s field's translations: %w", input.Field.Column, err)
		}
	}

	return nil
}

func decodedMap(value any) (map[string]any, error) {
	encoded, err := json.Marshal(value)
	if err != nil {
		return nil, err
	}
	decoded := map[string]any{}
	if err := json.Unmarshal(encoded, &decoded); err != nil {
		return nil, err
	}

	return decoded, nil
}

func isBlank(value any) bool {
	text, ok := value.(string)

	return value == nil || ok && strings.TrimSpace(text) == ""
}
