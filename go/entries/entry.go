// Package entries holds the entries, which show a record's values and write
// nothing, and the infolist that lays them out on a resource's View page.
// An entry is also a component of a form, beside its fields, and of the
// form's and the infolist's layouts.
package entries

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"
	"unicode/utf8"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// carrier makes an entry a form.Component, under a name that its type
// doesn't export.
type carrier = form.Entry

// operations is the pages that an entry shows on, or not.
var operations = []schema.Operation{schema.OperationCreate, schema.OperationEdit, schema.OperationView}

// source is where an entry's value comes from.
type source int

const (
	// sourceField is a column of the record.
	sourceField source = iota
	// sourceRelationship is a column of the records that a relationship
	// relates to the record.
	sourceRelationship
	// sourceComputed is what a function computes from the record.
	sourceComputed
	// sourceAggregate is a count, a sum, an average or the existence of the
	// records that a relationship relates to the record.
	sourceAggregate
)

// entry is what every entry shares: where its value comes from, its label,
// the pages and the users it shows to, its URL and its suffix action, and
// its place in its parent's grid. An entry type embeds it over itself, C,
// which each setter returns.
type entry[C any] struct {
	carrier
	self C

	source    source
	ptr       any
	column    string
	aggregate string
	name      string
	model     reflect.Type
	compute   func(record any) any

	label        string
	labelKey     *i18n.Label
	hiddenLabel  bool
	inlineLabel  bool
	hiddenOn     []schema.Operation
	visibleOn    []schema.Operation
	visibleFor   func(ctx context.Context) (bool, error)
	visible      func(record any) bool
	visibleModel reflect.Type
	placeholder  string
	helperText   string
	tooltip      string
	// texts are the catalog's labels of the entry's texts by their prop,
	// which each request reads in its locale.
	texts           map[string]*i18n.Label
	alignment       schema.Alignment
	url             func(record any) string
	urlModel        reflect.Type
	openURLInNewTab bool
	columnSpan      *schema.Responsive[schema.ColumnSpan]
	columnStart     *schema.Responsive[int]
	columnOrder     *schema.Responsive[int]
	suffixAction    reflect.Type
	suffixURLAction interface {
		BindAction(target bind.ActionTarget) (bind.ActionItem, error)
	}
	problems []error
}

// of sets up the entry of self, whose value is the column of field, a
// pointer to a field of the probe.
func (e *entry[C]) of(self C, binder form.EntryBinder, field any) {
	e.self, e.carrier, e.source, e.ptr = self, form.EntryOf(binder), sourceField, field
}

// ofRelationship sets up the entry of self, whose value is column of the
// records that relation relates to the record.
func (e *entry[C]) ofRelationship(self C, binder form.EntryBinder, relation any, column string) {
	e.self, e.carrier, e.source, e.ptr, e.column = self, form.EntryOf(binder), sourceRelationship, relation, column
}

// ofAggregate sets up the entry of self over fn, an aggregate function as
// Laravel for Go's model tags name it, of column of the records that
// relation relates, none for a count or an existence.
func (e *entry[C]) ofAggregate(self C, binder form.EntryBinder, relation any, fn, column string) {
	e.self, e.carrier, e.source, e.ptr, e.aggregate, e.column = self, form.EntryOf(binder), sourceAggregate, relation, fn, column
}

// ofComputed sets up the entry of self, named name, whose value is what
// state computes from a record of M.
func ofComputed[M any, C any](e *entry[C], self C, binder form.EntryBinder, name string, state func(record *M) any) {
	e.self, e.carrier, e.source, e.name = self, form.EntryOf(binder), sourceComputed, name
	e.model = reflect.TypeFor[M]()
	e.compute = func(record any) any { return state(record.(*M)) }
}

// Label sets the label, words or a catalog's key, which defaults to the
// entry's name in words.
func (e *entry[C]) Label[T i18n.Words](label T) C {
	e.label, e.labelKey = wordsOf(label)

	return e.self
}

// wordsOf returns words as they read at boot, a catalog's label's message
// in en, with the label that a request reads in its locale.
func wordsOf[T i18n.Words](words T) (string, *i18n.Label) {
	if label, ok := any(words).(i18n.Label); ok {
		return label.Message(context.Background()), &label
	}

	return any(words).(string), nil
}

// setText records label as the entry's text of prop, nil for words, the
// same in every locale.
func (e *entry[C]) setText(prop string, label *i18n.Label) {
	if e.texts == nil {
		e.texts = map[string]*i18n.Label{}
	}
	e.texts[prop] = label
}

// HiddenLabel reads the label out to screen readers alone.
func (e *entry[C]) HiddenLabel() C {
	e.hiddenLabel = true

	return e.self
}

// InlineLabel puts the label beside the value rather than above it.
func (e *entry[C]) InlineLabel() C {
	e.inlineLabel = true

	return e.self
}

// HiddenOn leaves the entry out of the pages of operations.
func (e *entry[C]) HiddenOn(operations ...schema.Operation) C {
	e.hiddenOn = append(e.hiddenOn, operations...)

	return e.self
}

// VisibleOn shows the entry only on the pages of operations.
func (e *entry[C]) VisibleOn(operations ...schema.Operation) C {
	e.visibleOn = append(e.visibleOn, operations...)

	return e.self
}

// VisibleFor shows the entry only to the users whom ability allows, a
// policy's function without a record. For any other user the View page
// leaves it out, with its value. An infolist's entry alone takes it: a
// form's entry hides with a layout's VisibleFor.
func (e *entry[C]) VisibleFor[U any](ability func() auth.Ability[U]) C {
	e.visibleFor = func(ctx context.Context) (bool, error) { return auth.Can(ctx, ability()) }

	return e.self
}

// VisibleFunc shows the entry only on the records of M for which visible
// holds. An infolist's entry alone takes it.
func (e *entry[C]) VisibleFunc[M any](visible func(record *M) bool) C {
	e.visibleModel = reflect.TypeFor[M]()
	e.visible = func(record any) bool { return visible(record.(*M)) }

	return e.self
}

// Placeholder sets the text shown when the entry has no value: words, or a
// catalog's label, which reads in the request's locale.
func (e *entry[C]) Placeholder[T i18n.Words](placeholder T) C {
	var key *i18n.Label
	e.placeholder, key = wordsOf(placeholder)
	e.setText("placeholder", key)

	return e.self
}

// HelperText sets the text shown under the value: words, or a catalog's
// label.
func (e *entry[C]) HelperText[T i18n.Words](text T) C {
	var key *i18n.Label
	e.helperText, key = wordsOf(text)
	e.setText("helperText", key)

	return e.self
}

// Tooltip sets the text shown on hover or focus of the value: words, or a
// catalog's label.
func (e *entry[C]) Tooltip[T i18n.Words](tooltip T) C {
	var key *i18n.Label
	e.tooltip, key = wordsOf(tooltip)
	e.setText("tooltip", key)

	return e.self
}

// Alignment aligns the value.
func (e *entry[C]) Alignment(alignment schema.Alignment) C {
	e.alignment = alignment

	return e.self
}

// URLFunc links the value to the URL that url gives a record of M. A URL
// that is empty, or isn't relative nor over the web, mail or the phone,
// links nowhere.
func (e *entry[C]) URLFunc[M any](url func(record *M) string) C {
	e.urlModel = reflect.TypeFor[M]()
	e.url = func(record any) string { return url(record.(*M)) }

	return e.self
}

// OpenURLInNewTab opens the entry's URL in a new tab.
func (e *entry[C]) OpenURLInNewTab() C {
	e.openURLInNewTab = true

	return e.self
}

// SuffixAction shows the resource's record action A, one of its
// RecordActions or ViewHeaderActions, after the value, on the record that
// the View page shows. An infolist's entry alone takes it, and the panel
// fails to boot when the resource offers no A:
//
//	entries.NewTextEntry(&p.PublishedAt).SuffixAction[Publish]()
func (e *entry[C]) SuffixAction[A any]() C {
	e.suffixAction = action.TypeOf(new(A))

	return e.self
}

// SuffixURLAction shows action after the value, with the URL that it opens
// on the record that the View page shows. An infolist's entry alone takes
// it.
func (e *entry[C]) SuffixURLAction[M any](action *action.URLAction[M]) C {
	e.suffixURLAction = action

	return e.self
}

// ColumnSpan spans columns of its parent's grid, from 1 to 255.
func (e *entry[C]) ColumnSpan(columns int) C {
	e.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))}

	return e.self
}

// ColumnSpanFull spans every column of its parent's grid.
func (e *entry[C]) ColumnSpanFull() C {
	e.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}

	return e.self
}

// ResponsiveColumnSpan spans columns of its parent's grid by the container's
// size.
func (e *entry[C]) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) C {
	e.columnSpan = &span

	return e.self
}

// ColumnStart sets the column of its parent's grid that it starts at.
func (e *entry[C]) ColumnStart(start schema.Responsive[int]) C {
	e.columnStart = new(grid.Counts(start))

	return e.self
}

// ColumnOrder sets where it sits in its parent's grid's order: before the
// others below zero, after them above it.
func (e *entry[C]) ColumnOrder(order schema.Responsive[int]) C {
	e.columnOrder = &order

	return e.self
}

// bound is an entry's base as it binds: its schema's shared props, what the
// panel reads of it for each record, the type of its value's field, or nil
// for a computed or related value, and the relationship it reads, if any.
type bound struct {
	base     schema.EntryBase
	entry    bind.Entry
	field    reflect.Type
	relation *bind.Relation
}

// bind binds the entry's base over probe in place.
func (e *entry[C]) bind(probe *bind.Probe, place bind.EntryPlace) (bound, error) {
	var b bound
	problems := slices.Clone(e.problems)
	switch e.source {
	case sourceField:
		field, err := probe.Resolve(e.ptr)
		if err != nil {
			return b, err
		}
		b.field, b.entry.Name = field.Type, field.Column
		b.entry.State = attribute(field.Column)
	case sourceRelationship:
		relation, err := probe.Relation(e.ptr)
		if err != nil {
			return b, err
		}
		b.relation, b.entry.Relations = &relation, []bind.Relation{relation}
		// A repeatable entry repeats the related records themselves.
		if e.column == "" {
			b.entry.Name = relation.Name
			break
		}
		if _, err := bind.ColumnOf(relation.Related, e.column); err != nil {
			return b, err
		}
		b.entry.Name = relation.Name + "__" + e.column
		b.entry.State = related(relation.Name, e.column)
	case sourceAggregate:
		relation, err := probe.Relation(e.ptr)
		if err != nil {
			return b, err
		}
		if e.column != "" {
			if _, err := bind.ColumnOf(relation.Related, e.column); err != nil {
				return b, err
			}
		}
		var field bind.Field
		if e.aggregate == "count" {
			field, err = probe.Count(relation)
		} else {
			field, err = probe.Aggregate(relation, e.aggregate, e.column)
		}
		if err != nil {
			return b, err
		}
		if !place.Infolist {
			return b, fmt.Errorf("the %s entry aggregates related records, which the View page loads with its record: put it in the resource's Infolist", field.Column)
		}
		b.field, b.entry.Name = field.Type, field.Column
		b.entry.State = attribute(field.Column)
		b.entry.Aggregate = &bind.Aggregate{Fn: e.aggregate, Column: e.column, Relation: relation, Field: field}
	case sourceComputed:
		if e.model != probe.Type() {
			return b, fmt.Errorf("the %s entry computes its value from a *%s, but it shows the records of %s: write its function over *%s", e.name, e.model.Name(), probe.Model(), probe.Model())
		}
		b.entry.Name = e.name
		compute := e.compute
		b.entry.State = func(_ context.Context, record any, _ schema.ResourceRecord) (any, error) {
			return compute(record), nil
		}
	}
	name := b.entry.Name
	for _, operation := range operations {
		if slices.Contains(e.hiddenOn, operation) || slices.Contains(place.HiddenOn, operation) ||
			len(e.visibleOn) > 0 && !slices.Contains(e.visibleOn, operation) {
			b.entry.HiddenOn = append(b.entry.HiddenOn, operation)
		}
	}
	b.entry.Lazy = place.Lazy
	if !place.Infolist && (e.visibleFor != nil || e.visible != nil || e.suffixAction != nil || e.suffixURLAction != nil) {
		problems = append(problems, fmt.Errorf("the %s entry's VisibleFor, VisibleFunc and suffix action apply on the View page: put it in the resource's Infolist, or hide it from the form with a layout's VisibleFor", name))
	}
	b.entry.VisibleFor = allowedBy(append(slices.Clone(place.VisibleFor), e.visibleFor)...)
	visibleOn := slices.Clone(place.VisibleOn)
	if e.visible != nil {
		if e.visibleModel != probe.Type() {
			problems = append(problems, fmt.Errorf("the %s entry's VisibleFunc reads a *%s, but it shows the records of %s: write it over *%s", name, e.visibleModel.Name(), probe.Model(), probe.Model()))
		}
		visibleOn = append(visibleOn, e.visible)
	}
	if len(visibleOn) > 0 {
		b.entry.VisibleOn = func(record any) bool {
			for _, visible := range visibleOn {
				if !visible(record) {
					return false
				}
			}
			return true
		}
	}
	if e.url != nil {
		if e.urlModel != probe.Type() {
			problems = append(problems, fmt.Errorf("the %s entry's URLFunc reads a *%s, but it shows the records of %s: write it over *%s", name, e.urlModel.Name(), probe.Model(), probe.Model()))
		}
		link := e.url
		b.entry.URL = func(record any) string {
			if location := link(record); location != "" && safeurl.IsSafe(location) {
				return location
			}
			return ""
		}
	}
	b.entry.SuffixAction = e.suffixAction
	if e.suffixURLAction != nil {
		item, err := e.suffixURLAction.BindAction(bind.ActionTarget{Probe: probe, Model: probe.Type()})
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s entry's suffix action: %w", name, err))
		} else {
			b.entry.SuffixURLAction = item.Action
		}
	}
	b.base = schema.EntryBase{
		Name:            name,
		Label:           e.label,
		HiddenLabel:     flagOn(e.hiddenLabel),
		InlineLabel:     flagOn(e.inlineLabel),
		HiddenOn:        b.entry.HiddenOn,
		Placeholder:     textOrNil(e.placeholder),
		HelperText:      textOrNil(e.helperText),
		Tooltip:         textOrNil(e.tooltip),
		Alignment:       e.alignment,
		OpenURLInNewTab: flagOn(e.openURLInNewTab),
		ColumnSpan:      e.columnSpan,
		ColumnStart:     e.columnStart,
		ColumnOrder:     e.columnOrder,
	}
	if b.base.Label == "" {
		b.base.Label = labelFor(name)
	}

	return b, errors.Join(problems...)
}

// props returns the props that the entry takes for each request: its label
// and its texts in the request's locale, when a catalog's key gives them.
func (e *entry[C]) props() func(ctx context.Context) (map[string]any, error) {
	labels := map[string]i18n.Label{}
	if e.labelKey != nil {
		labels["label"] = *e.labelKey
	}
	for prop, label := range e.texts {
		if label != nil {
			labels[prop] = *label
		}
	}
	if len(labels) == 0 {
		return nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		props := make(map[string]any, len(labels))
		for prop, label := range labels {
			props[prop] = label.Message(ctx)
		}
		return props, nil
	}
}

// finish records b's entry on probe, and converts component, the entry's
// built-in, into the open component that a form or an infolist carries.
func (e *entry[C]) finish(probe *bind.Probe, b bound, component schema.BuiltinComponent, err error) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	converted, convertErr := schema.ComponentOf(component)
	if err = errors.Join(err, convertErr); err != nil {
		return converted, nil, err
	}
	probe.AddEntry(b.entry)

	return converted, e.props(), nil
}

// attribute returns the state of an entry of a record's column: the
// column's value, as the browser receives it.
func attribute(column string) func(context.Context, any, schema.ResourceRecord) (any, error) {
	return func(_ context.Context, _ any, attributes schema.ResourceRecord) (any, error) {
		if value, ok := attributes[column]; ok {
			return value, nil
		}
		return nil, nil
	}
}

// related returns the state of an entry of column of the records that the
// relationship named relation relates: the column of the related record, or
// a list of the column of each, which the page reads from the relationship
// that it loads.
func related(relation, column string) func(context.Context, any, schema.ResourceRecord) (any, error) {
	return func(_ context.Context, _ any, attributes schema.ResourceRecord) (any, error) {
		value, ok := attributes[relation]
		if !ok {
			return nil, nil
		}
		var records any
		if err := json.Unmarshal(value, &records); err != nil {
			return nil, err
		}

		return columnOf(records, column), nil
	}
}

// columnOf returns column of record, a related record's JSON, or of each
// record of a list, leaving out those without one.
func columnOf(record any, column string) any {
	switch record := record.(type) {
	case map[string]any:
		return record[column]
	case []any:
		values := []any{}
		for _, item := range record {
			if value := columnOf(item, column); value != nil {
				values = append(values, value)
			}
		}
		return values
	}

	return nil
}

// textOf returns state as text, and whether it is text.
func textOf(state any) (string, bool) {
	switch state := state.(type) {
	case string:
		return state, true
	case jsontext.Value:
		var text string
		if json.Unmarshal(state, &text) == nil {
			return text, true
		}
	}

	return "", false
}

// allowedBy returns the check that every one of checks allows, or nil
// without any.
func allowedBy(checks ...func(ctx context.Context) (bool, error)) func(ctx context.Context) (bool, error) {
	checks = slices.DeleteFunc(checks, func(check func(ctx context.Context) (bool, error)) bool { return check == nil })
	if len(checks) == 0 {
		return nil
	}

	return func(ctx context.Context) (bool, error) {
		for _, check := range checks {
			if allowed, err := check(ctx); err != nil || !allowed {
				return false, err
			}
		}
		return true, nil
	}
}

// labelFor returns name in words: its words split at underscores, the first
// one capitalized.
func labelFor(name string) string {
	words := strings.Join(strings.FieldsFunc(name, func(c rune) bool { return c == '_' }), " ")
	if words == "" {
		return ""
	}
	first, size := utf8.DecodeRuneInString(words)

	return strings.ToUpper(string(first)) + words[size:]
}

// flagOn returns a pointer to true when on, for a prop that is off unless
// set.
func flagOn(on bool) *bool {
	if !on {
		return nil
	}

	return new(true)
}

// textOrNil returns a pointer to text, or nil when it is empty.
func textOrNil(text string) *string {
	if text == "" {
		return nil
	}

	return &text
}

// valueOf returns t, a column's type, without its pointer and without
// Laravel for Go's db.JSON around the value it holds.
func valueOf(t reflect.Type) reflect.Type {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if t.Kind() == reflect.Struct && t.PkgPath() == "go.laravel.com/db" && strings.HasPrefix(t.Name(), "JSON[") {
		if value, ok := t.FieldByName("V"); ok {
			t = value.Type
		}
	}

	return t
}

// joinProps returns the props that every one of props gives for a request,
// or nil when none gives any.
func joinProps(props ...func(ctx context.Context) (map[string]any, error)) func(ctx context.Context) (map[string]any, error) {
	props = slices.DeleteFunc(props, func(give func(ctx context.Context) (map[string]any, error)) bool { return give == nil })
	if len(props) == 0 {
		return nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		joined := map[string]any{}
		for _, give := range props {
			set, err := give(ctx)
			if err != nil {
				return nil, err
			}
			maps.Copy(joined, set)
		}
		return joined, nil
	}
}

// joinErrors joins problems, nil without any.
func joinErrors(problems []error) error {
	return errors.Join(problems...)
}
