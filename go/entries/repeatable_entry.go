package entries

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// MaxItemsForProcessing is how many items a RepeatableEntry shows at most by
// default: a record with more answers 413 rather than build every item's
// states.
const MaxItemsForProcessing = 1000

// RepeatableEntry repeats its entries once for each item: each record that
// a relationship relates to the record, or each item of a JSON list column.
// An infolist's entry alone, it shows on the View page, and its items load
// with the record.
type RepeatableEntry struct {
	entry[*RepeatableEntry]

	itemType  reflect.Type
	children  func(what string, columns schema.Responsive[int]) (bind.Infolist, error)
	decode    func(value jsontext.Value) (any, error)
	columns   schema.Responsive[int]
	grid      *schema.Responsive[int]
	table     []*TableColumn
	contained bool
	maxItems  int
}

// NewRepeatableEntry returns an entry that repeats its Schema for each item
// of the JSON list column of field, a pointer to a field of the probe:
//
//	entries.NewRepeatableEntry(&p.Credits).Schema(func(c *models.Credit) []form.Component { … })
func NewRepeatableEntry[V any](field *V) *RepeatableEntry {
	e := newRepeatableEntry()
	e.of(e, e, field)

	return e
}

// NewRelationshipRepeatableEntry returns an entry, named by the
// relationship, that repeats its Schema for each record that relation, a
// pointer to a has-many relationship's field of the probe, relates to the
// record:
//
//	entries.NewRelationshipRepeatableEntry(&m.Agenda).Schema(func(t *models.Talk) []form.Component { … })
func NewRelationshipRepeatableEntry[R any](relation *[]R) *RepeatableEntry {
	e := newRepeatableEntry()
	e.ofRelationship(e, e, relation, "")
	e.itemType = reflect.TypeFor[R]()

	return e
}

func newRepeatableEntry() *RepeatableEntry {
	return &RepeatableEntry{columns: grid.Columns(1), contained: true, maxItems: MaxItemsForProcessing}
}

// Schema sets what each item shows, entries and layouts of them, which
// build declares over a probe of the item, I.
func (e *RepeatableEntry) Schema[I any](build func(item *I) []form.Component) *RepeatableEntry {
	if e.itemType == nil {
		e.itemType = reflect.TypeFor[I]()
	}
	e.children = func(what string, columns schema.Responsive[int]) (bind.Infolist, error) {
		if e.itemType != reflect.TypeFor[I]() {
			return bind.Infolist{}, fmt.Errorf("%s's items are %s, but its Schema reads a *%s: write it over *%s", what, e.itemType, reflect.TypeFor[I](), e.itemType)
		}
		probe, item := bind.NewProbe[I]()

		return form.BindInfolist(probe, what, columns, build(item))
	}
	e.decode = func(value jsontext.Value) (any, error) {
		item := new(I)

		return item, json.Unmarshal(value, item)
	}

	return e
}

// Columns lays each item's entries out in columns.
func (e *RepeatableEntry) Columns(columns int) *RepeatableEntry {
	e.columns = grid.Columns(columns)

	return e
}

// Grid lays the items out in columns, rather than stacking them.
func (e *RepeatableEntry) Grid(columns int) *RepeatableEntry {
	e.grid = new(grid.Columns(columns))

	return e
}

// Table shows the items as the rows of a table, whose columns head the
// cells of the Schema's entries, one for each in order.
func (e *RepeatableEntry) Table(columns ...*TableColumn) *RepeatableEntry {
	e.table = append(e.table, columns...)

	return e
}

// WithoutContainer shows the items without the card around each of them.
func (e *RepeatableEntry) WithoutContainer() *RepeatableEntry {
	e.contained = false

	return e
}

// MaxItemsForProcessing shows at most items items: a record with more
// answers 413.
func (e *RepeatableEntry) MaxItemsForProcessing(items int) *RepeatableEntry {
	e.maxItems = items

	return e
}

// WithoutMaxItemsForProcessing shows every item, however many the record
// has.
func (e *RepeatableEntry) WithoutMaxItemsForProcessing() *RepeatableEntry {
	e.maxItems = 0

	return e
}

// BindEntry binds the entry over probe in place.
func (e *RepeatableEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bindItems(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	problems := []error{err}
	what := fmt.Sprintf("the %s entry", b.entry.Name)
	if !place.Infolist {
		problems = append(problems, fmt.Errorf("%s repeats its items on the View page: put it in the resource's Infolist", what))
	}
	repeatable := &schema.RepeatableEntry{EntryBase: b.base, Columns: e.columns, Grid: e.grid, Children: []schema.Component{}}
	if !e.contained {
		repeatable.Contained = new(false)
	}
	if e.children == nil {
		problems = append(problems, fmt.Errorf("%s shows nothing of its items: declare them with Schema", what))
		return e.finish(probe, b, schema.BuiltinComponent{RepeatableEntry: repeatable}, joinErrors(problems))
	}
	items, childErr := e.children(what, e.columns)
	if childErr != nil {
		problems = append(problems, childErr)
	}
	repeatable.Children = items.Schema.Components
	for _, child := range items.Entries {
		if child.Lazy != "" {
			problems = append(problems, fmt.Errorf("%s's items load with the record, so they hold no lazy section", what))
			break
		}
	}
	if len(e.table) > 0 && len(e.table) != len(repeatable.Children) {
		problems = append(problems, fmt.Errorf("%s's table has %d columns for %d components: give it a column for each component of its Schema", what, len(e.table), len(repeatable.Children)))
	}
	for _, column := range e.table {
		repeatable.Table = append(repeatable.Table, column.column)
	}
	name, decode, maxItems, relation := b.entry.Name, e.decode, e.maxItems, b.relation
	b.entry.State = func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
		var list []any
		if relation != nil {
			value := reflect.ValueOf(record).Elem().FieldByIndex(relation.Index)
			for i := range value.Len() {
				list = append(list, value.Index(i).Addr().Interface())
			}
		} else {
			var values []jsontext.Value
			if encoded, ok := attributes[name]; ok && string(encoded) != "null" {
				if err := json.Unmarshal(encoded, &values); err != nil {
					return nil, fmt.Errorf("the %s entry's column holds no list: %w", name, err)
				}
			}
			for _, value := range values {
				item, err := decode(value)
				if err != nil {
					return nil, err
				}
				list = append(list, item)
			}
		}
		if maxItems > 0 && len(list) > maxItems {
			return nil, web.Errorf(http.StatusRequestEntityTooLarge, "The %s entry processes at most %d items.", name, maxItems)
		}
		states := make([]schema.EntryStates, 0, len(list))
		for _, item := range list {
			itemStates, err := statesOf(ctx, items.Entries, item)
			if err != nil {
				return nil, err
			}
			states = append(states, itemStates)
		}
		return states, nil
	}

	return e.finish(probe, b, schema.BuiltinComponent{RepeatableEntry: repeatable}, joinErrors(problems))
}

// bindItems binds the entry's base, and refuses a relationship whose
// records it can't list.
func (e *RepeatableEntry) bindItems(probe *bind.Probe, place bind.EntryPlace) (bound, error) {
	b, err := e.bind(probe, place)
	if b.relation != nil && b.relation.Kind != "has_many" && b.relation.Kind != "belongs_to_many" {
		err = errors.Join(err, fmt.Errorf("the %s relationship is a %s, whose records a repeatable entry doesn't list: repeat a has_many or a belongs_to_many", b.relation.Name, b.relation.Kind))
	}

	return b, err
}

// statesOf returns the states of entries, the item's, on item, as the View
// page shows them.
func statesOf(ctx context.Context, entries []bind.Entry, item any) (schema.EntryStates, error) {
	states := schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}
	encoded, err := json.Marshal(item)
	if err != nil {
		return states, err
	}
	var attributes schema.ResourceRecord
	if err := json.Unmarshal(encoded, &attributes); err != nil {
		return states, err
	}
	var problems []error
	for _, entry := range entries {
		if entry.IsHiddenOn(halogen.OperationView) {
			continue
		}
		value, err := entry.State(ctx, item, attributes)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		encoded, err := json.Marshal(value)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		states.Values[entry.Name] = encoded
		if entry.URL != nil {
			if location := entry.URL(item); location != "" {
				states.URLs[entry.Name] = location
			}
		}
	}

	return states, errors.Join(problems...)
}

// TableColumn is a column of a RepeatableEntry's table, which heads the
// cells of one of its entries.
type TableColumn struct {
	column schema.RepeatableEntryColumn
}

// NewTableColumn returns a column headed by label.
func NewTableColumn(label string) *TableColumn {
	return &TableColumn{column: schema.RepeatableEntryColumn{Label: label}}
}

// HiddenHeaderLabel reads the header out to screen readers alone.
func (c *TableColumn) HiddenHeaderLabel() *TableColumn {
	c.column.HiddenHeaderLabel = new(true)

	return c
}

// WrapHeader wraps a long header onto more lines.
func (c *TableColumn) WrapHeader() *TableColumn {
	c.column.WrapHeader = new(true)

	return c
}

// Alignment aligns the header and its cells.
func (c *TableColumn) Alignment(alignment schema.Alignment) *TableColumn {
	c.column.Alignment = alignment

	return c
}

// Width sets the column's width, a CSS length such as "12rem".
func (c *TableColumn) Width(width string) *TableColumn {
	c.column.Width = &width

	return c
}
