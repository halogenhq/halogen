package table

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// column is what every column shares: what it shows of each record, its
// header, and how the user sorts, searches and toggles it. A column type
// embeds it over itself, C, which each setter returns so that the column's
// own setters chain after it.
type column[C any] struct {
	self C
	ptr  any
	// kind is what the column shows of each record.
	kind columnKind
	// relatedColumn is the related model's column that a relationship's
	// column shows, sums or averages.
	relatedColumn string
	// name, model and state are a computed column's name, the model whose
	// records state receives, and the function that computes its value.
	name     string
	model    reflect.Type
	state    func(record any) any
	sortBy   []any
	searchBy []any

	label                  string
	labelKey               *i18n.Label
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
	visibleFor             func(ctx context.Context) (bool, error)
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

// columnKind is what a column shows of each record.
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
	// What a function computes from it.
	kindComputed
)

// aggregates are the aggregate functions of the column kinds that hold one,
// as Laravel for Go's model tags name them.
var aggregates = map[columnKind]string{kindExists: "exists", kindSum: "sum", kindAvg: "avg"}

func newColumn[C any](self C, ptr any) column[C] {
	return column[C]{self: self, ptr: ptr}
}

// Label sets the column's header in place of the one its column's name
// gives, "Created at" for created_at: words, or a catalog's label, which
// reads in the request's locale:
//
//	table.NewTextColumn(&p.Stock).Label(shop.Label(ShopStock))
func (c *column[C]) Label[T i18n.Words](label T) C {
	c.label, c.labelKey = i18n.WordsOf(label)

	return c.self
}

// Sortable lets the column's header sort the table by it, ?sort=name, or
// ?sort=-name from the highest value down. Records without a value come
// last in both directions.
func (c *column[C]) Sortable() C {
	c.sortable = true

	return c.self
}

// Searchable makes the table's search, ?search=, look in the column.
func (c *column[C]) Searchable() C {
	c.searchable = true

	return c.self
}

// Toggleable lets the user hide and show the column from the table's
// column manager.
func (c *column[C]) Toggleable() C {
	c.toggleable = true

	return c.self
}

// ToggleableHiddenByDefault lets the user show the column from the table's
// column manager, where it starts hidden.
func (c *column[C]) ToggleableHiddenByDefault() C {
	c.toggleable, c.toggledHiddenByDefault = true, true

	return c.self
}

// Width sets the column's width, a CSS length such as "40%" or "12rem".
func (c *column[C]) Width(width string) C {
	c.width = width

	return c.self
}

// VisibleFrom shows the column from the container size size up, and leaves
// it out of narrower tables.
func (c *column[C]) VisibleFrom(size schema.ContainerSize) C {
	c.visibleFrom = size

	return c.self
}

// HeaderTooltip sets a tooltip on the column's header, which says more of
// what it shows: words, or a catalog's label, which reads in the request's
// locale.
func (c *column[C]) HeaderTooltip[T i18n.Words](tooltip T) C {
	var key *i18n.Label
	c.headerTooltip, key = i18n.WordsOf(tooltip)
	c.texts.set("headerTooltip", key)

	return c.self
}

// Alignment aligns the column's cells and header, such as
// schema.AlignmentEnd for numbers.
func (c *column[C]) Alignment(alignment schema.Alignment) C {
	c.alignment = alignment

	return c.self
}

// cells is what a column's functions give each record's cell, over the
// model's records.
type cells struct {
	model       reflect.Type
	tooltip     func(record any) string
	color       func(record any) schema.Color
	icon        func(record any) schema.Icon
	description func(record any) string
	url         func(record any) string
	problems    []error
}

// over records m as the model of a function's records.
func (c *cells) over(m reflect.Type, setter string) {
	if c.model != nil && c.model != m {
		c.problems = append(c.problems, fmt.Errorf("its %s takes a *%s, but another of its functions a *%s: write them over the same model", setter, m.Name(), c.model.Name()))
	}
	c.model = m
}

// state returns what gives each record's cell its state, or nil for a
// column without functions, or a problem when they take another model than
// probe's.
func (c *cells) state(probe *bind.Probe, column string) (func(record any) *schema.CellState, error) {
	if c.model == nil {
		return nil, nil
	}
	if c.model != probe.Type() {
		return nil, fmt.Errorf("the %s column's functions take a *%s, but the table lists %s: write them over *%s", column, c.model.Name(), probe.Model(), probe.Model())
	}
	if err := errors.Join(c.problems...); err != nil {
		return nil, fmt.Errorf("the %s column: %w", column, err)
	}

	return func(record any) *schema.CellState {
		state := schema.CellState{}
		if c.tooltip != nil {
			if tooltip := c.tooltip(record); tooltip != "" {
				state.Tooltip = &tooltip
			}
		}
		if c.color != nil {
			state.Color = c.color(record)
		}
		if c.icon != nil {
			state.Icon = c.icon(record)
		}
		if c.description != nil {
			if description := c.description(record); description != "" {
				state.Description = &description
			}
		}
		if c.url != nil {
			if url := c.url(record); url != "" && safeurl.IsSafe(url) {
				state.URL = &url
			}
		}
		if state == (schema.CellState{}) {
			return nil
		}

		return &state
	}, nil
}

// options returns what the column's setters set beside its schema.
func (c *column[C]) options() columnOptions {
	return columnOptions{hidden: c.hidden, nullsFirst: c.nulls == NullsFirst, exact: c.exact, collation: c.collation, visibleFor: c.visibleFor}
}

// columnOptions is what a column's setters set beside its schema: whether
// Hidden leaves it out, whether its sorts put nulls first, whether its
// search matches the exact text, its sorts' collation, and the users whom
// VisibleFor shows it to.
type columnOptions struct {
	hidden     bool
	nullsFirst bool
	exact      bool
	collation  Collation
	visibleFor func(ctx context.Context) (bool, error)
}

// Hidden leaves the column out of the table: out of its schema, the records
// the page receives, and its search, sorts and filters.
func (c *column[C]) Hidden() C {
	c.hidden = true

	return c.self
}

// VisibleFor shows the column only to the users whom ability allows, a
// policy's function without a record, which the panel asks on each request.
// For any other user the column is Hidden: out of the table's schema, the
// records the page receives, and its search, sorts and filters:
//
//	table.NewTextColumn(&p.Fee).VisibleFor(policies.ViewFee)
func (c *column[C]) VisibleFor[U any](ability func() auth.Ability[U]) C {
	c.visibleFor = func(ctx context.Context) (bool, error) { return auth.Can(ctx, ability()) }

	return c.self
}

// CardTitle makes the column the heading of the record's card, which shows
// the record where the table's container is too narrow for its rows. Once a
// column of the table takes a place on the card, the card shows only the
// columns that take one.
func (c *column[C]) CardTitle() C {
	c.card = schema.CardRoleTitle

	return c.self
}

// CardDescription shows the column as a line of text under the title of the
// record's card.
func (c *column[C]) CardDescription() C {
	c.card = schema.CardRoleDescription

	return c.self
}

// CardBadge shows the column as the badge beside the title of the record's
// card.
func (c *column[C]) CardBadge() C {
	c.card = schema.CardRoleBadge

	return c.self
}

// CardMeta shows the column among the short facts at the foot of the
// record's card.
func (c *column[C]) CardMeta() C {
	c.card = schema.CardRoleMeta

	return c.self
}

// WrapHeader wraps the header onto more lines rather than widen the column
// for it, for a long label over short values.
func (c *column[C]) WrapHeader() C {
	c.wrapHeader = true

	return c.self
}

// VerticalAlignment sets where the cells' content sits within the height of
// their rows, such as schema.VerticalAlignmentStart for a column beside one
// of several lines. It defaults to the middle.
func (c *column[C]) VerticalAlignment(alignment schema.VerticalAlignment) C {
	c.verticalAlignment = alignment

	return c.self
}

// Grow lets the column take the width that the other columns leave, where
// the others take the width of their content.
func (c *column[C]) Grow() C {
	c.grow = true

	return c.self
}

// SortNulls puts the records without a value where nulls says when the table
// is sorted by this column, in both directions. They come last by default,
// on every database.
func (c *column[C]) SortNulls(nulls Nulls) C {
	c.nulls = nulls

	return c.self
}

func (c *column[C]) resolve(probe *bind.Probe) (source, schema.ColumnBase, error) {
	shown, err := c.source(probe)
	if err != nil {
		return source{}, schema.ColumnBase{}, err
	}
	label := c.label
	if label == "" {
		label = shown.field.Label()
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

	return shown, base, errors.Join(c.problems...)
}

// source is what a column shows of each record: the attribute that holds
// it, by the column's name, and where the list reads it from.
type source struct {
	field bind.Field
	// related is the related record's column that the column shows, if any.
	related *bind.RelatedColumn
	// aggregate is the aggregate that the column shows, if any.
	aggregate *bind.Aggregate
	// computed is the column's function, if any, with the model's columns
	// that it sorts by and that the search looks in.
	computed *bind.Computed
	sortBy   []string
	searchBy []string
}

// source returns what the column shows of the probe's records, and fails
// on what the column can't do with it.
func (c *column[C]) source(probe *bind.Probe) (source, error) {
	switch c.kind {
	case kindField:
		field, err := probe.Resolve(c.ptr)
		return source{field: field}, err
	case kindComputed:
		return c.computedSource(probe)
	}
	relation, err := probe.Relation(c.ptr)
	if err != nil {
		return source{}, err
	}
	if relation.Kind == "morph_to" {
		return source{}, fmt.Errorf("the %s relationship is a morph_to, which relates records of several models: show a relationship to one", relation.Name)
	}
	switch c.kind {
	case kindCount:
		field, err := probe.Count(relation)
		if err != nil {
			return source{}, err
		}
		if c.searchable {
			return source{}, fmt.Errorf("the %s column counts records, which a search can't look in: leave Searchable off", field.Column)
		}
		return source{field: field, aggregate: &bind.Aggregate{Fn: "count", Relation: relation, Field: field}}, nil
	case kindRelated:
		return c.relatedSource(probe, relation)
	}
	if c.relatedColumn != "" {
		if _, err := bind.ColumnOf(relation.Related, c.relatedColumn); err != nil {
			return source{}, err
		}
	}
	fn := aggregates[c.kind]
	field, err := probe.Aggregate(relation, fn, c.relatedColumn)
	if err != nil {
		return source{}, err
	}
	if c.sortable || c.searchable {
		return source{}, fmt.Errorf("the %s column aggregates records, which the list neither sorts nor searches by: leave Sortable and Searchable off", field.Column)
	}

	return source{field: field, aggregate: &bind.Aggregate{Fn: fn, Relation: relation, Field: field, Column: c.relatedColumn}}, nil
}

// relatedSource returns the column of the record that relation relates to
// each record, which the list sorts and searches through a belongs-to
// relationship's foreign key.
func (c *column[C]) relatedSource(probe *bind.Probe, relation bind.Relation) (source, error) {
	related, err := bind.ColumnOf(relation.Related, c.relatedColumn)
	if err != nil {
		return source{}, err
	}
	name := relation.Name + "__" + c.relatedColumn
	if (c.sortable || c.searchable) && relation.Kind != "belongs_to" {
		return source{}, fmt.Errorf("the %s column shows a record of the %s relationship, whose kind is %s, but the list sorts and searches through a belongs_to alone: leave Sortable and Searchable off", name, relation.Name, relation.Kind)
	}

	return source{
		field: bind.Field{Column: name, Type: related.Type},
		related: &bind.RelatedColumn{
			Relation:   relation.Name,
			Table:      bind.TableOf(relation.Related),
			Key:        relation.OwnerKey,
			Owner:      probe.Table(),
			ForeignKey: relation.ForeignKey,
			Column:     c.relatedColumn,
			Text:       isText(related.Type),
		},
	}, nil
}

// computedSource returns a computed column's function over the probe's
// model, with the model's columns that it sorts by and that the search
// looks in.
func (c *column[C]) computedSource(probe *bind.Probe) (source, error) {
	if c.model != probe.Type() {
		return source{}, fmt.Errorf("the %s column computes its value from a *%s, but the table lists %s: write its function over *%s", c.name, c.model.Name(), probe.Model(), probe.Model())
	}
	shown := source{field: bind.Field{Column: c.name, Type: reflect.TypeFor[any]()}, computed: &bind.Computed{Name: c.name, State: c.state}}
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

// sortableBy sorts a computed column by the model's columns of fields in
// turn.
func (c *column[C]) sortableBy(fields []any) {
	c.sortable = true
	c.sortBy = append(c.sortBy, fields...)
}

// searchableBy makes the search look in the model's columns of fields for
// a computed column.
func (c *column[C]) searchableBy(fields []any) {
	c.searchable = true
	c.searchBy = append(c.searchBy, fields...)
}

// bound is a column once its model's column is known: its base, which the
// table's cards place, whether it is a text column and shows as a badge,
// what it shows, and its schema.
type bound struct {
	base  *schema.ColumnBase
	text  bool
	badge bool
	// label is the header's label from a catalog, if any.
	label *i18n.Label
	// texts are the catalog's labels of the column's other texts.
	texts   texts
	source  source
	builtin schema.BuiltinColumn
	// custom is the column that a component of the host's asset module
	// draws, in place of a built-in one.
	custom *schema.CustomColumn
	// image is whether the column shows images, which the card leaves off
	// its meta.
	image bool
	// storage is the disk that an image column reads its paths from.
	storage *files.Storage
	// render, when set, is what the column makes of a record's text before
	// the page receives it.
	render func(text string) string
	// cell, when set, gives each record's cell its state.
	cell func(record any) *schema.CellState
	// action is the type of the record action that a click on the cell
	// runs, which the resource checks it offers.
	action reflect.Type
	// editable, when set, is what a write of the column's cell checks.
	editable *bind.Editable
	// summaries is what the list computes of the column's values.
	summaries []bind.Summary
}

// ValueColor returns the color of the cells whose value is value.
func ValueColor(value any, color schema.Color) schema.ValueColor {
	encoded, _ := json.Marshal(value)

	return schema.ValueColor{Value: encoded, Color: color}
}

// ValueLabel returns the text that the cells whose value is value show.
func ValueLabel(value any, label string) schema.ValueLabel {
	encoded, _ := json.Marshal(value)

	return schema.ValueLabel{Value: encoded, Label: label}
}

// ValueIcon returns the icon of the cells whose value is value.
func ValueIcon(value any, icon schema.Icon) schema.ValueIcon {
	encoded, _ := json.Marshal(value)

	return schema.ValueIcon{Value: encoded, Icon: icon}
}

// checkValues returns a problem for each value of a cell's colors, labels or
// icons that isn't JSON.
func checkValues(column string, values ...[]byte) error {
	for _, value := range values {
		if len(value) == 0 {
			return fmt.Errorf("the %s column maps a value that isn't text, a number or a boolean", column)
		}
	}

	return nil
}

// requestTexts returns the catalog's labels of the column's texts by their
// prop, which each request reads in its locale.
func (c *column[C]) requestTexts() texts {
	return c.texts
}
