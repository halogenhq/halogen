package table

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/internal/sparkline"
	"halogenhq.dev/halogen/schema"
)

type column[Self any] struct {
	self Self
	site callsite.Site
	ptr  any
	kind columnKind
	// The related model's column that a relationship's column shows, sums or averages.
	relatedColumn string
	relatedBy     bind.RelatedColumns
	// A computed column's name, the model whose records state receives, the type that it computes, and the function
	// that computes it, or the one that loads a page's values at once.
	name     string
	model    reflect.Type
	computed reflect.Type
	state    func(ctx context.Context, record any) any
	load     func(ctx context.Context, records []any) ([]any, error)
	sortBy   []any
	searchBy []any
	// A join row's column: the join row's struct, and a function that returns a new one with a pointer to the field
	// that the column shows.
	joinRow   reflect.Type
	joinField func() (row, field any)
	trend     *sparkline.Trend

	label    string
	labelKey *i18n.Label
	// The label that the column's name gives a column that sets none, which
	// the panel's attribute map may word, as the column binds it.
	attributeLabel         *i18n.Label
	sortable               bool
	searchable             bool
	individually           bool
	withoutGlobalSearch    bool
	toggleable             bool
	toggledHiddenByDefault bool
	width                  string
	visibleFrom            schema.ContainerSize
	headerTooltip          string
	texts                  texts
	alignment              schema.Alignment
	hidden                 bool
	visibleFor             *bind.Ability
	card                   schema.CardRole
	wrapHeader             bool
	verticalAlignment      schema.VerticalAlignment
	grow                   bool
	nulls                  Nulls
	exact                  bool
	collation              Collation
	problems               []error
}

// Nulls is where a sort puts the records without a value.
type Nulls int

// The places of the records without a value.
const (
	// NullsLast puts them after the others, in both directions: the
	// default on every database.
	NullsLast Nulls = iota
	// NullsFirst puts them before the others, in both directions.
	NullsFirst
)

type columnKind int

const (
	// A column of the record.
	kindField columnKind = iota
	// A column of the record that a relationship relates to it.
	kindRelated
	// How many records a relationship relates to it.
	kindCount
	// Whether a relationship relates any record to it.
	kindExists
	// The sum of a column of the records that a relationship relates to it.
	kindSum
	// Their average.
	kindAvg
	// Their largest value.
	kindMax
	// Their smallest value.
	kindMin
	// What a function computes from it.
	kindComputed
	// A column of the join row that links it to a relation manager's owner.
	kindJoinRow
	// What a sparkline draws of the records that a relationship relates to it.
	kindTrend
)

// As Laravel Go's model tags name them.
var aggregates = map[columnKind]string{kindCount: "count", kindExists: "exists", kindSum: "sum", kindAvg: "avg", kindMax: "max", kindMin: "min"}

func newColumn[Self any](self Self, ptr any) column[Self] {
	return column[Self]{self: self, site: callsite.Here(), ptr: ptr}
}

func (c *column[Self]) declaredAt() callsite.Site { return c.site }

// Label sets the column's header in place of the one its column's name gives,
// "Created at" for created_at:
//
//	table.NewTextColumn(&p.Stock).Label("In stock")
func (c *column[Self]) Label[T i18n.Words](label T) Self {
	c.label, c.labelKey = messages.WordsOf(label)

	return c.self
}

// Sortable lets the column's header sort the table by it, ?sort=name, or
// ?sort=-name from the highest value down. Records without a value come
// last in both directions.
func (c *column[Self]) Sortable() Self {
	c.sortable = true

	return c.self
}

// Searchable makes the table's search, ?search=, look in the column.
func (c *column[Self]) Searchable() Self {
	c.searchable = true

	return c.self
}

// Toggleable lets the user hide and show the column from the table's
// column manager.
func (c *column[Self]) Toggleable() Self {
	c.toggleable = true

	return c.self
}

// ToggleableHiddenByDefault lets the user show the column from the table's
// column manager, where it starts hidden.
func (c *column[Self]) ToggleableHiddenByDefault() Self {
	c.toggleable, c.toggledHiddenByDefault = true, true

	return c.self
}

// Width sets the column's width, a CSS length such as "40%" or "12rem".
func (c *column[Self]) Width(width string) Self {
	c.width = width

	return c.self
}

// VisibleFrom shows the column from the container size size up, and leaves
// it out of narrower tables.
func (c *column[Self]) VisibleFrom(size schema.ContainerSize) Self {
	c.visibleFrom = size

	return c.self
}

// HeaderTooltip sets a tooltip on the column's header, which says more of what
// it shows.
func (c *column[Self]) HeaderTooltip[T i18n.Words](tooltip T) Self {
	var key *i18n.Label
	c.headerTooltip, key = messages.WordsOf(tooltip)
	c.texts.set("headerTooltip", key)

	return c.self
}

// Alignment aligns the column's cells and header, such as
// schema.AlignmentEnd for numbers.
func (c *column[Self]) Alignment(alignment schema.Alignment) Self {
	c.alignment = alignment

	return c.self
}

type cells struct {
	model       reflect.Type
	tooltip     func(ctx context.Context, record any) string
	color       func(record any) schema.Color
	currency    func(record any) string
	icon        func(record any) schema.Icon
	description func(ctx context.Context, record any) string
	url         func(ctx context.Context, record any) (string, error)
	problems    []error
}

func urlOver[M any](url func(ctx context.Context, record *M) (string, error)) func(ctx context.Context, record any) (string, error) {
	return func(ctx context.Context, record any) (string, error) { return url(ctx, rows.As[M](record)) }
}

func (c *cells) over(m reflect.Type, setter string) {
	if c.model != nil && c.model != m {
		c.problems = append(c.problems, fmt.Errorf("its %s takes a *%s, but another of its functions a *%s: write them over the same model", setter, m.Name(), c.model.Name()))
	}
	c.model = m
}

func (c *cells) state(probe *bind.Probe, column string) (cellState, error) {
	if c.model == nil {
		return nil, nil
	}
	if c.model != probe.Type() {
		return nil, fmt.Errorf("the %s column's functions take a *%s, but the table lists %s: write them over *%s", column, c.model.Name(), probe.Model(), probe.Model())
	}
	if err := errors.Join(c.problems...); err != nil {
		return nil, fmt.Errorf("the %s column: %w", column, err)
	}

	return func(ctx context.Context, record any) (*schema.CellState, error) {
		state := schema.CellState{}
		if c.tooltip != nil {
			if tooltip := c.tooltip(ctx, record); tooltip != "" {
				state.Tooltip = &tooltip
			}
		}
		if c.color != nil {
			state.Color = c.color(record)
		}
		if c.currency != nil {
			state.Currency = c.currency(record)
		}
		if c.icon != nil {
			state.Icon = c.icon(record)
		}
		if c.description != nil {
			if description := c.description(ctx, record); description != "" {
				state.Description = &description
			}
		}
		if c.url != nil {
			url, err := c.url(ctx, record)
			if err != nil {
				return nil, fmt.Errorf("the %s column's URL: %w", column, err)
			}
			if url != "" && safeurl.IsSafe(url) {
				state.URL = &url
			}
		}
		if state == (schema.CellState{}) {
			return nil, nil
		}

		return &state, nil
	}, nil
}

func (c *column[Self]) options() columnOptions {
	return columnOptions{hidden: c.hidden, nullsFirst: c.nulls == NullsFirst, exact: c.exact, collation: c.collation, visibleFor: c.visibleFor}
}

type columnOptions struct {
	hidden     bool
	nullsFirst bool
	exact      bool
	collation  Collation
	visibleFor *bind.Ability
}

// Hidden leaves the column out of the table: out of its schema, the records
// the page receives, and its search, sorts and filters.
func (c *column[Self]) Hidden() Self {
	c.hidden = true

	return c.self
}

// VisibleFor shows the column only to the users whom ability allows, a
// policy's function without a record, which the panel asks on each request.
// For any other user the column is Hidden: out of the table's schema, the
// records the page receives, and its search, sorts and filters:
//
//	table.NewTextColumn(&p.Fee).VisibleFor(policies.ViewFee)
func (c *column[Self]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	c.visibleFor = bind.AbilityOf(ability)

	return c.self
}

// CardTitle makes the column the heading of the record's card, which shows
// the record where the table's container is too narrow for its rows. Once a
// column of the table takes a place on the card, the card shows only the
// columns that take one.
func (c *column[Self]) CardTitle() Self {
	c.card = schema.CardRoleTitle

	return c.self
}

// CardDescription shows the column as a line of text under the title of the
// record's card.
func (c *column[Self]) CardDescription() Self {
	c.card = schema.CardRoleDescription

	return c.self
}

// CardBadge shows the column as the badge beside the title of the record's
// card. Of several, the first with a value takes that place, and the others
// join the short facts.
func (c *column[Self]) CardBadge() Self {
	c.card = schema.CardRoleBadge

	return c.self
}

// CardMeta shows the column among the short facts at the foot of the
// record's card.
func (c *column[Self]) CardMeta() Self {
	c.card = schema.CardRoleMeta

	return c.self
}

// WrapHeader wraps the header onto more lines rather than widen the column
// for it, for a long label over short values.
func (c *column[Self]) WrapHeader() Self {
	c.wrapHeader = true

	return c.self
}

// VerticalAlignment sets where the cells' content sits within the height of
// their rows, such as schema.VerticalAlignmentStart for a column beside one
// of several lines. It defaults to the middle.
func (c *column[Self]) VerticalAlignment(alignment schema.VerticalAlignment) Self {
	c.verticalAlignment = alignment

	return c.self
}

// Grow lets the column take the width that the other columns leave, where
// the others take the width of their content.
func (c *column[Self]) Grow() Self {
	c.grow = true

	return c.self
}

// SortNulls puts the records without a value where nulls says when the table
// is sorted by this column, in both directions. They come last by default,
// on every database.
func (c *column[Self]) SortNulls(nulls Nulls) Self {
	c.nulls = nulls

	return c.self
}

// The label that the request words: the column's own label, or the
// one that its column's name gives.
func (c *column[Self]) shownLabel() *i18n.Label {
	if c.labelKey != nil {
		return c.labelKey
	}

	return c.attributeLabel
}

func (c *column[Self]) resolve(probe *bind.Probe) (source, schema.ColumnBase, error) {
	shown, err := c.source(probe)
	if err != nil {
		return source{}, schema.ColumnBase{}, err
	}
	label := c.label
	c.attributeLabel = nil
	if label == "" {
		label = shown.field.Label()
		c.attributeLabel = new(i18n.AttributeLabel(shown.field.Column))
	}
	base := schema.ColumnBase{
		Name:        shown.field.Column,
		Label:       label,
		Sortable:    c.sortable,
		Searchable:  c.searchable && !c.withoutGlobalSearch,
		Toggleable:  c.toggleable,
		VisibleFrom: c.visibleFrom,
		Alignment:   c.alignment,
	}
	if c.searchable && c.individually {
		base.SearchableIndividually = new(true)
	}
	if c.toggledHiddenByDefault {
		base.ToggledHiddenByDefault = new(true)
	}
	if c.width != "" {
		base.Width = new(c.width)
	}
	if c.headerTooltip != "" {
		base.HeaderTooltip = new(c.headerTooltip)
	}
	base.Card, base.VerticalAlignment = c.card, c.verticalAlignment
	if c.wrapHeader {
		base.WrapHeader = new(true)
	}
	if c.grow {
		base.Grow = new(true)
	}

	return shown, base, errors.Join(append(slices.Clone(c.problems), c.visibleFor.Problem("the "+base.Name+" column's VisibleFor"))...)
}

type source struct {
	field     bind.Field
	related   *bind.RelatedColumn
	aggregate *bind.Aggregate
	trend     *bind.Trend
	computed  *bind.Computed
	joinRow   *bind.JoinRowColumn
	sortBy    []string
	searchBy  []string
}

// The related model's column that the constructor's function names.
func (c *column[Self]) relates(column bind.RelatedColumns) {
	c.relatedColumn, c.relatedBy = column.Name(), column
}

// A pointer into a related record, such as &p.Author.Name, shows the relationship's column.
func (c *column[Self]) relate(probe *bind.Probe) error {
	if c.kind != kindField {
		return nil
	}
	relation, column, err := probe.Related(c.ptr)
	if relation != nil {
		c.kind, c.ptr, c.relatedColumn = kindRelated, relation, column
	}

	return err
}

func (c *column[Self]) source(probe *bind.Probe) (source, error) {
	switch c.kind {
	case kindField:
		field, err := probe.Resolve(c.ptr)
		return source{field: field}, err
	case kindComputed:
		return c.computedSource(probe)
	case kindJoinRow:
		return c.joinRowSource()
	case kindTrend:
		return c.trendSource(probe)
	}
	relation, err := probe.Relation(c.ptr)
	if err != nil {
		return source{}, err
	}
	if relation.Kind == "morph_to" {
		return source{}, fmt.Errorf("the %s relationship is a morph_to, which relates records of several models: show a relationship to one", relation.Name)
	}
	if err := c.relatedBy.Check(relation.Related); err != nil {
		return source{}, fmt.Errorf("the %s relationship's column: %w", relation.Name, err)
	}
	switch c.kind {
	case kindRelated:
		return c.relatedSource(probe, relation)
	}
	if c.relatedColumn != "" {
		if _, err := bind.ColumnOf(relation.Related, c.relatedColumn); err != nil {
			return source{}, err
		}
	}
	aggregate, err := probe.AggregateOf(relation, aggregates[c.kind], c.relatedBy)
	if err != nil {
		return source{}, err
	}
	name := aggregate.Field.Column
	switch {
	case c.searchable:
		return source{}, fmt.Errorf("the %s column computes its value from related records, which a search can't look in: leave Searchable off", name)
	case c.sortable && c.kind == kindExists:
		return source{}, fmt.Errorf("the %s column only tells whether there are related records, which the list can't sort by: sort by a count of them", name)
	case c.sortable && c.kind != kindCount && relation.OfMany:
		return source{}, fmt.Errorf("the %s relationship picks one record of several, whose total the list can't sort by: leave Sortable off the %s column", relation.Name, name)
	case c.sortable && c.kind != kindCount && relation.Scope != "" && bind.HoldsJoinRow(relation.Related):
		return source{}, fmt.Errorf("the %s relationship holds join rows and has a scope, by whose total the list can't sort: leave Sortable off the %s column", relation.Name, name)
	}

	return source{field: aggregate.Field, aggregate: &aggregate}, nil
}

// The list sorts through a belongs-to relationship's foreign key, and searches through the relationships that it can
// read in a subquery.
func (c *column[Self]) relatedSource(probe *bind.Probe, relation bind.Relation) (source, error) {
	related, err := bind.ColumnOf(relation.Related, c.relatedColumn)
	if err != nil {
		return source{}, err
	}
	name := relation.Name + "__" + c.relatedColumn
	if c.sortable && relation.Kind != "belongs_to" {
		return source{}, fmt.Errorf("the %s column shows a record of the %s relationship, whose kind is %s, but the list sorts through a belongs_to alone: leave Sortable off", name, relation.Name, relation.Kind)
	}
	column, err := probe.RelatedColumnOf(relation, c.relatedColumn)
	if err != nil && c.searchable {
		return source{}, err
	}
	column.Relation, column.Kind, column.Model, column.Column = relation.Name, relation.Kind, relation.Related, c.relatedColumn

	shown := related.Type
	if probe.Type().FieldByIndex(relation.Index).Type.Kind() == reflect.Slice {
		shown = reflect.SliceOf(related.Type)
	}
	// A record has no related value where either column may hold NULL. Only a belongs-to's key is the model's own.
	nullable := related.Type.Kind() == reflect.Pointer
	if key, err := bind.ColumnOf(probe.Type(), relation.ForeignKey); relation.Kind != "belongs_to" || err != nil || key.Type.Kind() == reflect.Pointer {
		nullable = true
	}

	column.Text, column.Nullable = isText(related.Type), nullable

	return source{field: bind.Field{Column: name, Type: shown}, related: &column}, nil
}

func (c *column[Self]) relatedLink(probe *bind.Probe, name string) (*bind.RelatedLink, error) {
	if c.kind != kindRelated {
		return nil, fmt.Errorf("the %s column shows no related record that URLToRelated can link to: name its column, as in NewTextColumn(&p.Author.Name), or link with URLFunc", name)
	}
	relation, err := probe.Relation(c.ptr)
	if err != nil {
		return nil, err
	}
	if probe.Type().FieldByIndex(relation.Index).Type.Kind() == reflect.Slice {
		return nil, fmt.Errorf("the %s column can't link to its related record: the %s relationship relates several records. Link a column of a relationship to one record, or drop URLToRelated", name, relation.Name)
	}

	return &bind.RelatedLink{Name: name, Model: relation.Related, Index: relation.Index}, nil
}

func (c *column[Self]) relatedPeek(probe *bind.Probe, peek *bind.Peek, name string) (*bind.RelatedPeek, error) {
	if c.kind != kindRelated {
		return nil, fmt.Errorf("the %s column shows no related record that Peek can open: name its column, as in NewTextColumn(&p.Author.Name), or drop Peek", name)
	}
	relation, err := probe.Relation(c.ptr)
	if err != nil {
		return nil, err
	}

	return peek.Bind(probe, relation, "the "+name+" column", name)
}

func (c *column[Self]) computedSource(probe *bind.Probe) (source, error) {
	if c.model != probe.Type() {
		return source{}, fmt.Errorf("the %s column computes its value from a *%s, but the table lists %s: write its function over *%s", c.name, c.model.Name(), probe.Model(), probe.Model())
	}
	if c.load != nil && (c.sortable || c.searchable) {
		return source{}, fmt.Errorf("the %s column loads its values after the rows, so the list can't sort by it or search it: leave it unsortable and unsearchable", c.name)
	}
	shown := source{field: bind.Field{Column: c.name, Type: c.computed}, computed: &bind.Computed{Name: c.name, State: c.state, Load: c.load}}
	var problems []error
	for _, ptr := range c.sortBy {
		field, err := probe.Resolve(ptr)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s column's sort: %w", c.name, err))
			continue
		}
		shown.sortBy = append(shown.sortBy, field.Column)
	}
	for _, ptr := range c.searchBy {
		field, err := probe.Resolve(ptr)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s column's search: %w", c.name, err))
			continue
		}
		shown.searchBy = append(shown.searchBy, field.Column)
	}
	if c.sortable && len(c.sortBy) == 0 {
		problems = append(problems, fmt.Errorf("the %s column is computed, which the list sorts by the model's columns that SortableBy names", c.name))
	}
	if c.searchable && len(c.searchBy) == 0 {
		problems = append(problems, fmt.Errorf("the %s column is computed, which the search looks in through the model's columns that SearchableBy names", c.name))
	}

	return shown, errors.Join(problems...)
}

func (c *column[Self]) ofJoinRow(row reflect.Type, field func() (any, any)) {
	c.kind, c.joinRow, c.joinField = kindJoinRow, row, field
}

// The list's query reads the related model's table, which holds none of the join row's columns.
func (c *column[Self]) joinRowSource() (source, error) {
	if c.joinRow.Kind() != reflect.Struct {
		return source{}, fmt.Errorf("its join row is a %s: take a struct with a field for each column of the join table that it shows", c.joinRow)
	}
	row, ptr := c.joinField()
	field, err := bind.ProbeOf(row).Resolve(ptr)
	if err != nil {
		return source{}, fmt.Errorf("its join row: %w", err)
	}
	if c.sortable || c.searchable {
		return source{}, fmt.Errorf("the %s column shows a column of the join row %s, which the list neither sorts nor searches by: leave Sortable and Searchable off", field.Column, c.joinRow.Name())
	}

	return source{field: field, joinRow: &bind.JoinRowColumn{Row: c.joinRow, Field: field}}, nil
}

func (c *column[Self]) sortableBy(fields []any) {
	c.sortable = true
	c.sortBy = append(c.sortBy, fields...)
}

func (c *column[Self]) searchableBy(fields []any) {
	c.searchable = true
	c.searchBy = append(c.searchBy, fields...)
}

type bound struct {
	base    *schema.ColumnBase
	text    bool
	badge   bool
	label   *i18n.Label
	texts   texts
	source  source
	builtin schema.BuiltinColumn
	custom  *schema.CustomColumn
	// A custom column's own props for a request, when the labels in them read in its language.
	hostProps func(ctx context.Context) (jsontext.Value, error)
	// The labels of a select column's options, by their value, and of a column's values, by their JSON.
	options, labels messages.Labels
	// An image stays off the card's meta.
	image   bool
	storage *files.Storage
	// Whether the images open over the page.
	opensImages bool
	// What the column makes of a record's text before the page receives it.
	render func(text string) string
	// Gives each record's cell its state.
	cell func(ctx context.Context, record any) (*schema.CellState, error)
	// Whether a function gives the cells an icon.
	cellIcon bool
	// Gives each record's amount its currency.
	currency func(record any) string
	// What fills a progress column's bar, when it is the record's own.
	maximum *bind.Maximum
	// What links each record's cell to its related record.
	link *bind.RelatedLink
	// What its cells show of the related record in a card.
	peek *bind.RelatedPeek
	// The type of the record action that a click on the cell runs, which the resource checks it offers.
	action reflect.Type
	// What a write of the column's cell checks.
	editable  *bind.Editable
	summaries []bind.Summary
	// Whether the column shows a translatable column's value in the request's content locale.
	translatable bool
}

// ValueColor returns the color of the cells whose value is value.
func ValueColor(value any, color schema.Color) schema.ValueColor {
	encoded, _ := json.Marshal(value)

	return schema.ValueColor{Value: encoded, Color: color}
}

// ValueLabel returns what the cells whose value is value show.
func ValueLabel[T i18n.Words](value any, label T) i18n.ValueLabel {
	encoded, _ := json.Marshal(value)

	return i18n.ValueLabel{Value: encoded, Label: i18n.LabelOf(label)}
}

// ValueIcon returns the icon of the cells whose value is value.
func ValueIcon(value any, icon schema.Icon) schema.ValueIcon {
	encoded, _ := json.Marshal(value)

	return schema.ValueIcon{Value: encoded, Icon: icon}
}

func checkValues(column string, values ...[]byte) error {
	for _, value := range values {
		if len(value) == 0 {
			return fmt.Errorf("the %s column maps a value that isn't text, a number or a boolean", column)
		}
	}

	return nil
}

func (c *column[Self]) requestTexts() texts {
	return c.texts
}
