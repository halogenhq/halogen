package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// TranslationDriver reads and writes a translatable field's column of a
// record, a JSON object from content locale to value. A plugin implements it
// over its translations package and gives it to the panel's
// TranslationDriver, so that Halogen names no package. Each method takes its
// locale, since Laravel Go keeps none of its own, and record, a pointer to
// the resource's model, so that the package runs the model's own mutator,
// accessor and fallback, and dispatches its events.
type TranslationDriver interface {
	// IsTranslatable reports whether column of model, a zero record of the
	// resource's model, holds translations, which the panel asks of each
	// translatable field when it boots.
	IsTranslatable(model any, column string) bool
	// GetTranslation returns record's value of column in locale, through the
	// model's accessor, or with fallback in the locale that the package falls
	// back to for record, with the locale that holds it, and false when
	// neither holds a value.
	GetTranslation(ctx context.Context, record any, column, locale string, fallback bool) (value any, from string, ok bool, err error)
	// SetTranslation sets record's value of column in locale to value in
	// memory, as the package's setter does: through the model's mutator, and
	// dispatching the package's event. The write that follows stores it.
	SetTranslation(ctx context.Context, record any, column, locale string, value any) error
	// ForgetTranslation removes record's value of column in locale in memory,
	// as the package does.
	ForgetTranslation(ctx context.Context, record any, column, locale string) error
	// FallbackLocale returns the locale that a read with the fallback falls
	// back to in ctx's application, which a list's search looks in beside the
	// shown one, or "" when reads don't fall back.
	FallbackLocale(ctx context.Context) string
}

type contentLocale struct {
	code     string
	label    string
	labelKey *i18n.Label
}

// ContentLocale adds locale, such as vi, to the content locales that a
// translatable field keeps a value in, pt_BR's under pt-BR, after those that
// came before it, labelled for the switcher at the top of the form with: an editor may write
// Vietnamese in an English panel. The first is the one whose value an
// expression reads, and the one that a required field needs unless it names
// others. A form starts in the reader's own locale when the panel lists it,
// else in the first:
//
//	panel.ContentLocale("en", "English").ContentLocale("vi", "Vietnamese")
//
// The panel fails to boot when a locale isn't a BCP 47 tag, is named twice
// or has no label, and when a form has a translatable field and the panel
// names no content locale.
func (p *Panel[U]) ContentLocale[T i18n.Words](locale string, label T) *Panel[U] {
	words, key := messages.WordsOf(label)
	p.engine.languages.contentLocales = append(p.engine.languages.contentLocales, contentLocale{code: strings.ReplaceAll(locale, "_", "-"), label: words, labelKey: key})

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
		if _, err := localize.Tag(locale.code); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's content locales: %w", p.id, err))
		}
		if slices.ContainsFunc(locales[:i], func(other contentLocale) bool { return strings.EqualFold(other.code, locale.code) }) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel names the content locale %s twice: name each once", p.id, locale.code))
		}
		if strings.TrimSpace(locale.label) == "" {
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
		for _, column := range resource.searchedLocaleMaps() {
			if driver == nil || !driver.IsTranslatable(reflect.New(column.Model).Interface(), column.Column) {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource searches the JSON column %s, which the panel's translation driver doesn't translate: declare it among the related model's translatable columns, or leave it unsearchable", p.id, resource.Labels().Slug, column.Name()))
			}
		}
	}

	return problems
}

// The related records' JSON columns that the resource's list and global search look in.
func (r *resource) searchedLocaleMaps() []bind.RelatedColumn {
	columns := slices.Concat(r.resolved.list.SearchRelated, r.search.related)
	for _, searched := range r.resolved.list.Individual {
		columns = append(columns, searched.Related...)
	}
	var maps []bind.RelatedColumn
	for _, column := range columns {
		field, err := bind.ColumnOf(column.Model, column.Column)
		if err == nil && bind.IsLocaleMap(field.Type) && !slices.ContainsFunc(maps, func(known bind.RelatedColumn) bool { return known.Name() == column.Name() }) {
			maps = append(maps, column)
		}
	}

	return maps
}

// A translatable field, column, entry or filter of a resource, which the boot checks.
type translatedPart struct {
	part, column string
	required     []string
}

func (r *resource) translated() []translatedPart {
	var parts []translatedPart
	for _, input := range r.resolved.inputs {
		if input.Translatable {
			parts = append(parts, translatedPart{part: "field", column: input.Field.Column, required: input.RequiredLocales})
		}
	}
	for _, column := range r.resolved.list.Translatable {
		parts = append(parts, translatedPart{part: "column", column: column})
	}
	for _, filter := range r.resolved.list.Filters {
		if filter.Locales {
			parts = append(parts, translatedPart{part: "filter", column: filter.Column})
		}
	}
	if r.resolved.entries.infolist != nil {
		for _, entry := range bind.TranslatableEntries(r.resolved.entries.infolist.Entries) {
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

// translate sets on record, through the panel's driver, each translatable column that written takes, over what stored
// holds: the value of each content locale that differs from stored's, a blank one removing the locale, and the locales
// that the panel doesn't list as stored holds them. A create has no stored record. The write then takes what record holds.
// A locale whose value is unchanged isn't set again, so that its mutator doesn't run on a value that it gave.
func (r *resource) translate(ctx context.Context, record, stored any, written *written) error {
	var driver TranslationDriver
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		driver = panel.languages.translationDriver
	}
	codes := bind.ContentLocaleCodes(ctx)
	for _, input := range written.inputs {
		if !input.Translatable {
			continue
		}
		if driver == nil {
			return fmt.Errorf("halogen: the %s field is translatable, and the panel has no TranslationDriver", input.Field.Column)
		}
		held := map[string]any{}
		if stored != nil {
			var err error
			if held, err = decodedMap(reflect.ValueOf(stored).Elem().FieldByIndex(input.Field.Index).Interface()); err != nil {
				return err
			}
		}
		column := reflect.ValueOf(record).Elem().FieldByIndex(input.Field.Index)
		// A copy of the stored record shares its map, which the driver mustn't change.
		if err := upload.SetPlain(column, held); err != nil {
			return fmt.Errorf("halogen: the %s field's translations: %w", input.Field.Column, err)
		}
		sent, err := decodedMap(written.of(input.Field).Interface())
		if err != nil {
			return err
		}
		for _, locale := range codes {
			value, ok := sent[locale]
			_, kept := held[locale]
			switch {
			case !ok:
			case isBlank(value):
				if kept {
					err = driver.ForgetTranslation(ctx, record, input.Field.Column, locale)
				}
			case !kept || !reflect.DeepEqual(value, held[locale]):
				err = driver.SetTranslation(ctx, record, input.Field.Column, locale, value)
			}
			if err != nil {
				return err
			}
		}
		written.of(input.Field).Set(column)
	}

	return nil
}

func hasTranslatable(written *written) bool {
	return slices.ContainsFunc(written.inputs, func(input bind.Input) bool { return input.Translatable })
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

// titleTranslations returns the panel's translation driver, or nil when it doesn't translate the column that titles the
// resource's records, with the content locale that the request shows.
func (r *resource) titleTranslations(ctx context.Context) (TranslationDriver, string) {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok || panel.languages.translationDriver == nil || r.titleFunc != nil || r.resolved.titleColumn == "" ||
		!panel.languages.translationDriver.IsTranslatable(r.model.New(), r.resolved.titleColumn) {
		return nil, ""
	}

	return panel.languages.translationDriver, cmp.Or(bind.ShownContentLocale(ctx), panel.languages.contentLocalesIn(ctx).Active)
}

func (r *resource) translatedTitle(ctx context.Context, driver TranslationDriver, record any, locale string) (string, error) {
	value, _, ok, err := driver.GetTranslation(ctx, record, r.resolved.titleColumn, locale, true)
	if err != nil || !ok || value == nil {
		return "", err
	}

	return fmt.Sprint(value), nil
}

// addTranslatedTitle adds to values, what a page shows of record, the record's title where the title column holds a value
// for each locale. A hook may have changed what the form starts with, and then the title is the changed value.
func (r *resource) addTranslatedTitle(ctx context.Context, values schema.ResourceRecord, record any) error {
	shown := values[r.resolved.titleColumn]
	if shown.Kind() != '{' {
		return nil
	}
	driver, locale := r.titleTranslations(ctx)
	if driver == nil {
		return nil
	}
	stored, err := wire.NewWriter().Attribute(record, r.resolved.titleColumn)
	if err != nil {
		return err
	}
	var held, own map[string]any
	if err := errors.Join(json.Unmarshal(shown, &held), json.Unmarshal(stored, &own)); err != nil {
		return err
	}
	var title string
	if reflect.DeepEqual(held, own) {
		title, err = r.translatedTitle(ctx, driver, record, locale)
	} else {
		value := held[locale]
		if isBlank(value) {
			value = held[driver.FallbackLocale(ctx)]
		}
		if value != nil {
			title = fmt.Sprint(value)
		}
	}
	if err != nil {
		return err
	}
	encoded, err := json.Marshal(title)
	values[schema.RecordTitle] = encoded

	return err
}

// showEntries puts entries, the values that a page's entries show of a record, in values. An entry of the title column
// that shows text names the record by that text.
func (r *resource) showEntries(values, entries schema.ResourceRecord) {
	maps.Copy(values, entries)
	if shown, ok := entries[r.resolved.titleColumn]; ok && r.titleFunc == nil && shown.Kind() != '{' {
		delete(values, schema.RecordTitle)
	}
}
