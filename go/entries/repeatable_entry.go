package entries

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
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
	if b.relation == nil && b.field != nil {
		if list := valueOf(b.field); list.Kind() != reflect.Slice {
			problems = append(problems, fmt.Errorf("%s repeats a list of items, which its column, of type %s, doesn't hold: use a db.JSON[[]%s]", what, b.field, e.itemType))
		} else if list.Elem() != e.itemType {
			problems = append(problems, fmt.Errorf("%s's items are %s, but its Schema reads a *%s: write it over *%s", what, list.Elem(), e.itemType, list.Elem()))
		}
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
	// The page loads the relationships that the items' entries read with
	// the items themselves.
	for _, child := range items.Entries {
		for _, nested := range child.Relations {
			if b.relation == nil {
				problems = append(problems, fmt.Errorf("%s's items are a JSON column's, which relate to no records: its %s entry can't read the %s relationship", what, child.Name, nested))
				continue
			}
			b.entry.Relations = append(b.entry.Relations, b.relation.Name+"."+nested)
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
		denied, err := deniedEntries(ctx, items.Entries)
		if err != nil {
			return nil, err
		}
		states := make([]schema.EntryStates, 0, len(list))
		for _, item := range list {
			itemStates, err := statesOf(ctx, items.Entries, denied, item)
			if err != nil {
				return nil, err
			}
			states = append(states, itemStates)
		}
		return states, nil
	}
	component, labels, err := e.finish(probe, b, schema.BuiltinComponent{RepeatableEntry: repeatable}, joinErrors(problems))

	return component, joinProps(labels, shownItems(items, e.table)), err
}

// shownItems returns the props that the entry takes for each request when
// its items' entries or layouts, or its table's headers, vary by user or
// locale: its children, and its table's columns, as the user sees them,
// without the entries that their VisibleFor hides from the user and the
// layouts that those leave empty.
func shownItems(items bind.Infolist, table []*TableColumn) func(ctx context.Context) (map[string]any, error) {
	if len(items.Adjustments) == 0 && !slices.ContainsFunc(items.Entries, func(entry bind.Entry) bool { return entry.VisibleFor != nil }) &&
		!slices.ContainsFunc(table, func(column *TableColumn) bool { return column.labelKey != nil }) {
		return nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		denied, err := deniedEntries(ctx, items.Entries)
		if err != nil {
			return nil, err
		}
		children := []schema.Component{}
		var columns []schema.RepeatableEntryColumn
		for i, component := range items.Schema.Components {
			// Each of the item's components is adjusted alone, so that a
			// table keeps the column of each that stays.
			var own []bind.Adjustment
			for _, adjustment := range items.Adjustments {
				if adjustment.Path[0] == i {
					adjustment.Path = append([]int{0}, adjustment.Path[1:]...)
					own = append(own, adjustment)
				}
			}
			adjusted, err := bind.Adjust(ctx, own, schema.Form{Components: []schema.Component{component}})
			if err != nil {
				return nil, err
			}
			kept, err := bind.ShownComponents(adjusted.Components, denied, nil)
			if err != nil {
				return nil, err
			}
			if len(kept) == 0 {
				continue
			}
			children = append(children, kept[0])
			if len(table) > 0 {
				columns = append(columns, table[i].schema(ctx))
			}
		}
		props := map[string]any{"children": children}
		if len(table) > 0 {
			props["table"] = columns
		}
		return props, nil
	}
}

// deniedEntries returns the names of the entries among entries that their
// VisibleFor, or their layouts', hides from the user on ctx.
func deniedEntries(ctx context.Context, entries []bind.Entry) (map[string]bool, error) {
	denied := map[string]bool{}
	for _, entry := range entries {
		if entry.VisibleFor == nil {
			continue
		}
		visible, err := entry.VisibleFor(ctx)
		if err != nil {
			return nil, err
		}
		if !visible {
			denied[entry.Name] = true
		}
	}

	return denied, nil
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
// page shows them: none of an entry that the user may not see, denied, or
// that its VisibleFunc hides on the item.
func statesOf(ctx context.Context, entries []bind.Entry, denied map[string]bool, item any) (schema.EntryStates, error) {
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
		if denied[entry.Name] || entry.IsHiddenOn(halogen.OperationView) || entry.VisibleOn != nil && !entry.VisibleOn(item) {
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
	column   schema.RepeatableEntryColumn
	labelKey *i18n.Label
}

// NewTableColumn returns a column headed by label, words or a catalog's key,
// which reads in the request's locale.
func NewTableColumn[T i18n.Words](label T) *TableColumn {
	if key, ok := any(label).(i18n.Label); ok {
		return &TableColumn{column: schema.RepeatableEntryColumn{Label: key.Message(context.Background())}, labelKey: &key}
	}

	return &TableColumn{column: schema.RepeatableEntryColumn{Label: any(label).(string)}}
}

// schema returns the column as the request on ctx reads it.
func (c *TableColumn) schema(ctx context.Context) schema.RepeatableEntryColumn {
	column := c.column
	if c.labelKey != nil {
		column.Label = c.labelKey.Message(ctx)
	}

	return column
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
