// Package entries holds the entries, which show a record's values and write
// nothing, and the infolist that lays them out on a resource's View page.
// An entry is also a component of a form, beside its fields, and of the
// form's and the infolist's layouts.
//
// The entries and what goes with them, by what they are for:
//
//   - Text: [NewTextEntry], [NewComputedTextEntry] for what no column holds, and [NewLoadedTextEntry] for what
//     another service holds.
//   - Code, and keys with their values: [NewCodeEntry] and [NewKeyValueEntry].
//   - Icons, images, colors and files: [NewIconEntry], [NewImageEntry], [NewColorEntry] and [NewFileEntry].
//   - Progress and trends: [NewProgressEntry], [NewCountProgressEntry], [NewSumProgressEntry], [NewSparklineEntry]
//     and [NewLoadedSparklineEntry].
//   - Relations: [NewRelationshipTextEntry], [NewCountTextEntry], [NewExistsTextEntry], [NewSumTextEntry],
//     [NewAvgTextEntry], [NewMaxTextEntry] and [NewMinTextEntry].
//   - Lists of items: [NewRepeatableEntry] and [NewRelationshipRepeatableEntry], with [NewTableColumn] for a table.
//   - Values that a plugin keeps in rows of its own: [NewRelatedTextEntry], [NewRelatedImageEntry] and
//     [NewRelatedCustomEntry].
//   - Of the application's own: [NewCustomEntry] and [NewComputedCustomEntry].
//   - A card of a related record, over the link to it: [NewPeek].
package entries

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/internal/sparkline"
	"halogenhq.dev/halogen/schema"
)

// Its own name keeps the embedded form.Component's type unexported.
type carrier = form.Entry

type binds = func(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error)

var operations = []schema.Operation{schema.OperationCreate, schema.OperationEdit, schema.OperationView}

type source int

const (
	sourceField source = iota
	// A column of the records that a relationship relates to the record.
	sourceRelationship
	// What a function computes from the record.
	sourceComputed
	// A count, a sum, an average or the existence of the records that a relationship relates to the record.
	sourceAggregate
	// What a sparkline draws of the records that a relationship relates to the record.
	sourceTrend
	// A plugin's related value, which a field of the record that no column holds keeps.
	sourceRelated
)

type entry[Self any] struct {
	carrier
	self Self

	source    source
	ptr       any
	column    string
	relatedBy bind.RelatedColumns
	aggregate string
	trend     *sparkline.Trend
	name      string
	model     reflect.Type
	computed  reflect.Type
	compute   func(ctx context.Context, record any) any
	// Reads a loaded entry's value of the record from another service.
	load func(ctx context.Context, record any) (any, error)

	label    string
	labelKey *i18n.Label
	// The name that labels an entry that sets no label, which the panel's
	// attribute map may word, as the entry binds it.
	attribute    string
	hiddenLabel  bool
	inlineLabel  bool
	hiddenOn     []schema.Operation
	visibleOn    []schema.Operation
	visibleFor   *bind.Ability
	visible      func(record any) bool
	visibleModel reflect.Type
	placeholder  string
	helperText   string
	tooltip      string
	onRecord     onRecord
	// The labels of the entry's texts by their prop, which each request reads in its locale.
	texts           map[string]*i18n.Label
	alignment       schema.Alignment
	url             func(ctx context.Context, record any) (string, error)
	urlModel        reflect.Type
	openURLInNewTab bool
	columnSpan      *schema.Responsive[schema.ColumnSpan]
	columnStart     *schema.Responsive[int]
	columnOrder     *schema.Responsive[int]
	suffixAction    reflect.Type
	suffixURLAction bind.ActionBinder
	problems        []error
}

func (e *entry[Self]) of(self Self, binding binds, field any) {
	e.self, e.source, e.ptr = self, sourceField, field
	e.Binds(binding)
}

func (e *entry[Self]) ofRelated(self Self, binding binds, field any) {
	e.self, e.source, e.ptr = self, sourceRelated, field
	e.Binds(binding)
}

func (e *entry[Self]) ofRelationship(self Self, binding binds, relation any) {
	e.self, e.source, e.ptr = self, sourceRelationship, relation
	e.Binds(binding)
}

func (e *entry[Self]) ofAggregate(self Self, binding binds, relation any, fn string) {
	e.self, e.source, e.ptr, e.aggregate = self, sourceAggregate, relation, fn
	e.Binds(binding)
}

// The related model's column that the constructor's function names.
func (e *entry[Self]) relates(column bind.RelatedColumns) {
	e.column, e.relatedBy = column.Name(), column
}

// A pointer into a related record, such as &p.Author.Name, shows the relationship's column.
func (e *entry[Self]) relate(probe *bind.Probe) error {
	if e.source != sourceField {
		return nil
	}
	relation, column, err := probe.Related(e.ptr)
	if relation != nil {
		e.source, e.ptr, e.column = sourceRelationship, relation, column
	}

	return err
}

func (e *entry[Self]) ofTrend(self Self, binding binds, trend *sparkline.Trend) {
	e.self, e.source, e.trend = self, sourceTrend, trend
	e.Binds(binding)
}

func ofLoaded[M any, K comparable, V, Self any](e *entry[Self], self Self, binding binds, name string, key func(record *M) K, load func(ctx context.Context, keys []K) (map[K]V, error)) {
	e.self, e.source, e.name = self, sourceComputed, name
	e.Binds(binding)
	e.model, e.computed = reflect.TypeFor[M](), reflect.TypeFor[V]()
	e.load = func(ctx context.Context, record any) (any, error) {
		at := key(rows.As[M](record))
		found, err := load(ctx, []K{at})
		if err != nil {
			return nil, err
		}
		if value, ok := found[at]; ok {
			return value, nil
		}

		return nil, nil
	}
}

func ofComputed[M, V, Self any](e *entry[Self], self Self, binding binds, name string, state func(ctx context.Context, record *M) V) {
	e.self, e.source, e.name = self, sourceComputed, name
	e.Binds(binding)
	e.model, e.computed = reflect.TypeFor[M](), reflect.TypeFor[V]()
	e.compute = func(ctx context.Context, record any) any { return state(ctx, rows.As[M](record)) }
}

// Label sets the label, which defaults to the entry's name in words.
func (e *entry[Self]) Label[T i18n.Words](label T) Self {
	e.label, e.labelKey = messages.WordsOf(label)

	return e.self
}

func (e *entry[Self]) setText(prop string, label *i18n.Label) {
	if e.texts == nil {
		e.texts = map[string]*i18n.Label{}
	}
	e.texts[prop] = label
}

// HiddenLabel reads the label out to screen readers alone.
func (e *entry[Self]) HiddenLabel() Self {
	e.hiddenLabel = true

	return e.self
}

// InlineLabel puts the label beside the value rather than above it.
func (e *entry[Self]) InlineLabel() Self {
	e.inlineLabel = true

	return e.self
}

// HiddenOn leaves the entry out of the pages of operations.
func (e *entry[Self]) HiddenOn(operations ...schema.Operation) Self {
	e.hiddenOn = append(e.hiddenOn, operations...)

	return e.self
}

// VisibleOn shows the entry only on the pages of operations.
func (e *entry[Self]) VisibleOn(operations ...schema.Operation) Self {
	e.visibleOn = append(e.visibleOn, operations...)

	return e.self
}

// VisibleFor shows the entry only to the users whom ability allows, a
// policy's function without a record. For any other user the View page
// leaves it out, with its value. An infolist's entry alone takes it: a
// form's entry hides with a layout's VisibleFor.
func (e *entry[Self]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	e.visibleFor = bind.AbilityOf(ability)

	return e.self
}

// VisibleFunc shows the entry only on the records of M for which visible
// holds. An infolist's entry alone takes it. On the View page, visible reads
// the relationships that the infolist's entries show, which are nil or empty
// where the user reaches no related record. A representation of the HTTP API
// asks no visible where the user can't read one of them, or of an entry in a
// lens's row expansion, and leaves the entry's name out.
func (e *entry[Self]) VisibleFunc[M any](visible func(record *M) bool) Self {
	e.visibleModel = reflect.TypeFor[M]()
	e.visible = func(record any) bool { return visible(rows.As[M](record)) }

	return e.self
}

// Placeholder sets the text shown when the entry has no value.
func (e *entry[Self]) Placeholder[T i18n.Words](placeholder T) Self {
	var key *i18n.Label
	e.placeholder, key = messages.WordsOf(placeholder)
	e.setText("placeholder", key)

	return e.self
}

// HelperText sets the text shown under the value.
func (e *entry[Self]) HelperText[T i18n.Words](text T) Self {
	var key *i18n.Label
	e.helperText, key = messages.WordsOf(text)
	e.setText("helperText", key)

	return e.self
}

// Tooltip sets the text shown on hover or focus of the value.
func (e *entry[Self]) Tooltip[T i18n.Words](tooltip T) Self {
	var key *i18n.Label
	e.tooltip, key = messages.WordsOf(tooltip)
	e.setText("tooltip", key)

	return e.self
}

// TooltipFunc sets the record's tooltip to what tooltip returns for it, in
// place of Tooltip's, which shows for "".
func (e *entry[Self]) TooltipFunc[M any](tooltip func(ctx context.Context, record *M) string) Self {
	e.onRecord.over(reflect.TypeFor[M](), "TooltipFunc")
	e.onRecord.tooltip = func(ctx context.Context, record any) string { return tooltip(ctx, rows.As[M](record)) }

	return e.self
}

// Alignment aligns the value.
func (e *entry[Self]) Alignment(alignment schema.Alignment) Self {
	e.alignment = alignment

	return e.self
}

// URLFunc links the value to the URL that url gives a record of M. A URL
// that is empty, or isn't relative nor over the web, mail or the phone,
// links nowhere, and an error fails the page.
func (e *entry[Self]) URLFunc[M any](url func(ctx context.Context, record *M) (string, error)) Self {
	e.urlModel = reflect.TypeFor[M]()
	e.url = func(ctx context.Context, record any) (string, error) { return url(ctx, rows.As[M](record)) }

	return e.self
}

// OpenURLInNewTab opens the entry's URL in a new tab.
func (e *entry[Self]) OpenURLInNewTab() Self {
	e.openURLInNewTab = true

	return e.self
}

// SuffixAction shows the resource's record action A, one of its
// RecordActions or ViewHeaderActions, after the value, on the record that
// the View page shows. An infolist's entry alone takes it, and the panel
// fails to boot when the resource offers no A:
//
//	entries.NewTextEntry(&p.PublishedAt).SuffixAction[Publish]()
func (e *entry[Self]) SuffixAction[A any]() Self {
	e.suffixAction = bind.TypeOf(new(A))

	return e.self
}

// SuffixURLAction shows action after the value, with the URL that it opens
// on the record that the View page shows. An infolist's entry alone takes
// it.
func (e *entry[Self]) SuffixURLAction[M any](action *action.URLAction[M]) Self {
	e.suffixURLAction = action

	return e.self
}

// ColumnSpan spans columns of its parent's grid, from 1 to 255.
func (e *entry[Self]) ColumnSpan(columns int) Self {
	e.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))}

	return e.self
}

// ColumnSpanFull spans every column of its parent's grid.
func (e *entry[Self]) ColumnSpanFull() Self {
	e.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}

	return e.self
}

// ResponsiveColumnSpan spans columns of its parent's grid by the container's
// size.
func (e *entry[Self]) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) Self {
	e.columnSpan = &span

	return e.self
}

// ColumnStart sets the column of its parent's grid that it starts at.
func (e *entry[Self]) ColumnStart(start schema.Responsive[int]) Self {
	e.columnStart = new(grid.Counts(start))

	return e.self
}

// ColumnOrder sets where it sits in its parent's grid's order: before the
// others below zero, after them above it.
func (e *entry[Self]) ColumnOrder(order schema.Responsive[int]) Self {
	e.columnOrder = &order

	return e.self
}

// field is nil for the related records that a repeatable entry repeats.
type bound struct {
	base     schema.EntryBase
	entry    bind.Entry
	field    reflect.Type
	relation *bind.Relation
}

func (e *entry[Self]) bind(probe *bind.Probe, place bind.EntryPlace) (bound, error) {
	var b bound
	problems := slices.Clone(e.problems)
	switch e.source {
	case sourceField, sourceRelated:
		resolve := probe.Resolve
		if e.source == sourceRelated {
			resolve = probe.ResolveRelated
		}
		field, err := resolve(e.ptr)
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
		if !place.Infolist {
			return b, fmt.Errorf("the %s entry shows related records, which the View page loads with its record: put it in the resource's Infolist", relation.Name)
		}
		if err := e.relatedBy.Check(relation.Related); err != nil {
			return b, fmt.Errorf("the %s relationship's column: %w", relation.Name, err)
		}
		// A repeatable entry repeats the related records themselves.
		if e.column == "" {
			b.entry.Name = relation.Name
			break
		}
		column, err := bind.ColumnOf(relation.Related, e.column)
		if err != nil {
			return b, err
		}
		b.field = column.Type
		if probe.Type().FieldByIndex(relation.Index).Type.Kind() == reflect.Slice {
			b.field = reflect.SliceOf(column.Type)
		}
		b.entry.Name = relation.Name + "__" + e.column
		b.entry.State, b.entry.RelatedColumn = related(relation, e.column), e.column
	case sourceAggregate:
		relation, err := probe.Relation(e.ptr)
		if err != nil {
			return b, err
		}
		if err := e.relatedBy.Check(relation.Related); err != nil {
			return b, fmt.Errorf("the %s relationship's column: %w", relation.Name, err)
		}
		aggregate, err := probe.AggregateOf(relation, e.aggregate, e.relatedBy)
		if err != nil {
			return b, err
		}
		field := aggregate.Field
		if !place.Infolist {
			return b, fmt.Errorf("the %s entry aggregates related records, which the View page loads with its record: put it in the resource's Infolist", field.Column)
		}
		b.field, b.entry.Name = field.Type, field.Column
		b.entry.State = attribute(field.Column)
		b.entry.Aggregate = &aggregate
	case sourceTrend:
		trend, err := e.trend.Bind(probe)
		if err != nil {
			return b, err
		}
		if !place.Infolist {
			return b, fmt.Errorf("the %s entry draws related records, which the View page loads with its record: put it in the resource's Infolist", trend.Field.Column)
		}
		b.field, b.entry.Name, b.entry.Trend = trend.Field.Type, trend.Field.Column, &trend
	case sourceComputed:
		if e.model != probe.Type() {
			return b, fmt.Errorf("the %s entry computes its value from a *%s, but it shows the records of %s: write its function over *%s", e.name, e.model.Name(), probe.Model(), probe.Model())
		}
		if e.load != nil && !place.Infolist {
			return b, fmt.Errorf("the %s entry loads its value from another service, which the View page reads with its record: put it in the resource's Infolist", e.name)
		}
		b.field, b.entry.Name = e.computed, e.name
		compute, load := e.compute, e.load
		b.entry.State = func(ctx context.Context, record any, _ schema.ResourceRecord) (any, error) {
			if load != nil {
				return load(ctx, record)
			}
			return compute(ctx, record), nil
		}
	}
	if e.source != sourceComputed {
		b.entry.Type = b.field
	}
	name := b.entry.Name
	for _, operation := range operations {
		if slices.Contains(e.hiddenOn, operation) || slices.Contains(place.HiddenOn, operation) ||
			len(e.visibleOn) > 0 && !slices.Contains(e.visibleOn, operation) {
			b.entry.HiddenOn = append(b.entry.HiddenOn, operation)
		}
	}
	// The panel's boot names an operation that isn't one, so the schema keeps it.
	for _, operation := range slices.Concat(e.hiddenOn, e.visibleOn) {
		if !slices.Contains(operations, operation) {
			b.entry.HiddenOn = append(b.entry.HiddenOn, operation)
		}
	}
	b.entry.Lazy, b.entry.Conditional = place.Lazy, place.Conditional
	if !place.Infolist && (e.visibleFor != nil || e.visible != nil || e.suffixAction != nil || e.suffixURLAction != nil) {
		problems = append(problems, fmt.Errorf("the %s entry's VisibleFor, VisibleFunc and suffix action apply on the View page: put it in the resource's Infolist, or hide it from the form with a layout's VisibleFor", name))
	}
	problems = append(problems, e.visibleFor.Problem("the "+name+" entry's VisibleFor"))
	b.entry.VisibleFor = bind.AllOf(append(slices.Clone(place.VisibleFor), e.visibleFor)...)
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
		b.entry.URL = func(ctx context.Context, record any) (string, error) {
			location, err := link(ctx, record)
			if err != nil {
				return "", fmt.Errorf("the %s entry's URL: %w", name, err)
			}
			if !safeurl.IsSafe(location) {
				return "", nil
			}

			return location, nil
		}
	}
	if given := e.onRecord; len(given.models) > 0 {
		b.entry.OnRecord = given.state
		for _, setter := range slices.Sorted(maps.Keys(given.models)) {
			if model := given.models[setter]; model != probe.Type() {
				problems = append(problems, fmt.Errorf("the %s entry's %s takes a *%s, but it shows the records of %s: write it over *%s", name, setter, model.Name(), probe.Model(), probe.Model()))
			}
		}
		if given.icon != nil && !place.Infolist {
			problems = append(problems, fmt.Errorf("the %s entry's IconFunc applies on the View page: put it in the resource's Infolist, or name each value's icon with Icons", name))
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
		HiddenLabel:     optional.Of(e.hiddenLabel),
		InlineLabel:     optional.Of(e.inlineLabel),
		HiddenOn:        b.entry.HiddenOn,
		Placeholder:     optional.Of(e.placeholder),
		HelperText:      optional.Of(e.helperText),
		Tooltip:         optional.Of(e.tooltip),
		Alignment:       e.alignment,
		OpenURLInNewTab: optional.Of(e.openURLInNewTab),
		ColumnSpan:      e.columnSpan,
		ColumnStart:     e.columnStart,
		ColumnOrder:     e.columnOrder,
	}
	e.attribute = ""
	if b.base.Label == "" {
		b.base.Label, e.attribute = localize.ColumnWords(name), name
	}
	b.entry.Label, b.entry.LabelKey = b.base.Label, e.labelKey
	if b.entry.LabelKey == nil && e.attribute != "" {
		b.entry.LabelKey = new(i18n.AttributeLabel(e.attribute))
	}

	return b, errors.Join(problems...)
}

func (e *entry[Self]) props() func(ctx context.Context) (map[string]any, error) {
	labels := map[string]i18n.Label{}
	switch {
	case e.labelKey != nil:
		labels["label"] = *e.labelKey
	case e.attribute != "":
		labels["label"] = i18n.AttributeLabel(e.attribute)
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

// withLabels returns props with the entry's labels, shown, in the request's
// language, by keys.
func withLabels(props func(ctx context.Context) (map[string]any, error), shown []schema.ValueLabel, keys messages.Labels) func(ctx context.Context) (map[string]any, error) {
	if len(keys) == 0 {
		return props
	}

	return func(ctx context.Context) (map[string]any, error) {
		own := map[string]any{}
		if props != nil {
			set, err := props(ctx)
			if err != nil {
				return nil, err
			}
			maps.Copy(own, set)
		}
		own["labels"] = bind.LabelValues(shown, keys.In(ctx))
		return own, nil
	}
}

// One press can't both open a file and follow a link.
func (e *entry[Self]) linkProblem(name string) error {
	if e.url == nil {
		return nil
	}

	return fmt.Errorf("the %s entry opens its files and links to a URL: remove its URLFunc", name)
}

func (e *entry[Self]) finish(probe *bind.Probe, b bound, component schema.BuiltinComponent, err error) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	converted, convertErr := schema.ComponentOf(component)
	if err = errors.Join(err, convertErr); err != nil {
		return converted, nil, err
	}
	probe.AddEntry(b.entry)

	return converted, e.props(), nil
}

func attribute(column string) func(context.Context, any, schema.ResourceRecord) (any, error) {
	return func(_ context.Context, _ any, attributes schema.ResourceRecord) (any, error) {
		if value, ok := attributes[column]; ok {
			return value, nil
		}
		return nil, nil
	}
}

func related(relation bind.Relation, column string) func(context.Context, any, schema.ResourceRecord) (any, error) {
	return func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
		value, ok := attributes[relation.Name]
		if !ok {
			return nil, nil
		}
		if shown, ok, err := bind.RelatedTranslation(ctx, record, relation, column); ok || err != nil {
			return shown, err
		}
		var records any
		if err := json.Unmarshal(value, &records); err != nil {
			return nil, err
		}

		return columnOf(records, column), nil
	}
}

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

// textOf returns the text of state, of whatever type holds it.
func textOf(state any) (string, bool) {
	encoded, err := json.Marshal(state)
	if err != nil {
		return "", false
	}
	var text *string
	if json.Unmarshal(encoded, &text) != nil || text == nil {
		return "", false
	}

	return *text, true
}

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

func joinErrors(problems []error) error {
	return errors.Join(problems...)
}
