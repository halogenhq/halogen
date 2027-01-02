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

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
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
	schemas   []itemSchema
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
	e.of(e, e.bindEntry, field)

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
	e.ofRelationship(e, e.bindEntry, relation)
	e.itemType = reflect.TypeFor[R]()

	return e
}

// An item's components, which build declares over a probe of a *item.
type itemSchema struct {
	item  reflect.Type
	build func(item any) []form.Component
}

func newRepeatableEntry() *RepeatableEntry {
	return &RepeatableEntry{columns: grid.Columns(1), contained: true, maxItems: MaxItemsForProcessing}
}

// Schema adds what each item shows, entries and layouts of them, which
// build declares over a probe of the item, I, after what the entry shows
// already.
func (e *RepeatableEntry) Schema[I any](build func(item *I) []form.Component) *RepeatableEntry {
	if e.itemType == nil {
		e.itemType = reflect.TypeFor[I]()
	}
	e.schemas = append(e.schemas, itemSchema{item: reflect.TypeFor[I](), build: func(item any) []form.Component { return build(item.(*I)) }})

	return e
}

// The components of every Schema, bound over one probe of the item.
func (e *RepeatableEntry) children(what string) (bind.Infolist, error) {
	for _, declared := range e.schemas {
		if declared.item != e.itemType {
			return bind.Infolist{}, fmt.Errorf("%s's items are %s, but its Schema reads a *%s: write it over *%s", what, e.itemType, declared.item, e.itemType)
		}
	}
	item := reflect.New(e.itemType).Interface()
	probe := bind.ProbeOfNew(item)

	return bind.Declared(func() (bind.Infolist, error) {
		var components []form.Component
		for _, declared := range e.schemas {
			components = append(components, declared.build(item)...)
		}

		items, err := form.New(components...).BindInfolistLayout(probe, what, e.columns)

		return items, errors.Join(err, items.ConditionProblem(what))
	})
}

// Columns lays each item's entries out in columns.
func (e *RepeatableEntry) Columns(columns int) *RepeatableEntry {
	e.columns = grid.Columns(columns)

	return e
}

// ResponsiveColumns lays each item's entries out in columns that follow the
// item's size.
func (e *RepeatableEntry) ResponsiveColumns(columns schema.Responsive[int]) *RepeatableEntry {
	e.columns = grid.Counts(columns)

	return e
}

// Grid lays the items out in columns, rather than stacking them.
func (e *RepeatableEntry) Grid(columns int) *RepeatableEntry {
	e.grid = new(grid.Columns(columns))

	return e
}

// Table shows the items as the rows of a table, whose columns head the
// cells of the Schema's entries, one for each in order, in place of the
// columns of an earlier Table.
func (e *RepeatableEntry) Table(columns ...*TableColumn) *RepeatableEntry {
	e.table = columns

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

func (e *RepeatableEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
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
	if len(e.schemas) == 0 {
		problems = append(problems, fmt.Errorf("%s shows nothing of its items: declare them with Schema", what))
		return e.finish(probe, b, schema.BuiltinComponent{RepeatableEntry: repeatable}, joinErrors(problems))
	}
	if b.relation == nil && b.field != nil {
		if list := bind.ValueType(b.field); list.Kind() != reflect.Slice {
			problems = append(problems, fmt.Errorf("%s repeats a list of items, which its column, of type %s, doesn't hold: use a db.JSON[[]%s]", what, b.field, e.itemType))
		} else if list.Elem() != e.itemType {
			problems = append(problems, fmt.Errorf("%s's items are %s, but its Schema reads a *%s: write it over *%s", what, list.Elem(), e.itemType, list.Elem()))
		}
	}
	items, childErr := e.children(what)
	if childErr != nil {
		problems = append(problems, childErr)
	}
	repeatable.Children, b.entry.Items = items.Schema.Components, items.Entries
	for _, child := range items.Entries {
		if child.Lazy != "" {
			problems = append(problems, fmt.Errorf("%s's items load with the record, so they hold no lazy section", what))
			break
		}
	}
	b.entry.OpensFiles = slices.ContainsFunc(items.Entries, func(child bind.Entry) bool { return child.OpensFiles })
	// An item's relationships would load past their related resources'
	// scopes, so the items show their own columns alone.
	for _, child := range items.Entries {
		if child.Trend != nil {
			problems = append(problems, fmt.Errorf("%s's items show their own columns alone, but its %s entry draws their related records: load the numbers with NewLoadedSparklineEntry", what, child.Name))
		}
		if len(child.Relations) > 0 {
			problems = append(problems, fmt.Errorf("%s's items show their own columns alone, but its %s entry reads their %s relationship: show a column of the item", what, child.Name, child.Relations[0].Name))
		}
	}
	if len(e.table) > 0 && len(e.table) != len(repeatable.Children) {
		problems = append(problems, fmt.Errorf("%s's table has %d columns for %d components: give it a column for each component of its Schema", what, len(e.table), len(repeatable.Children)))
	}
	for _, column := range e.table {
		repeatable.Table = append(repeatable.Table, column.column)
	}
	name, itemType, maxItems, relation := b.entry.Name, e.itemType, e.maxItems, b.relation
	b.entry.Repeated = func(record any, attributes schema.ResourceRecord) ([]any, error) {
		var list []any
		if relation != nil {
			value := reflect.ValueOf(record).Elem().FieldByIndex(relation.Index)
			for i := range value.Len() {
				list = append(list, value.Index(i).Addr().Interface())
			}
			return list, nil
		}
		var values []jsontext.Value
		if encoded, ok := attributes[name]; ok && string(encoded) != "null" {
			if err := json.Unmarshal(encoded, &values); err != nil {
				return nil, fmt.Errorf("the %s entry's column holds no list: %w", name, err)
			}
		}
		for _, value := range values {
			item := reflect.New(itemType).Interface()
			if err := json.Unmarshal(value, item); err != nil {
				return nil, err
			}
			list = append(list, item)
		}
		return list, nil
	}
	repeated := b.entry.Repeated
	b.entry.State = func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
		list, err := repeated(record, attributes)
		if err != nil {
			return nil, err
		}
		if len(list) > maxItems {
			return nil, web.Errorf(http.StatusRequestEntityTooLarge, "The %s entry processes at most %d items.", name, maxItems)
		}
		denied, err := deniedEntries(ctx, items.Entries)
		if err != nil {
			return nil, err
		}
		shown := bind.WithoutMaximums(items.Entries, func(column string) bool { return denied[column] })
		states := make([]schema.EntryStates, 0, len(list))
		for _, item := range list {
			ofItem := ctx
			if relation != nil {
				ofItem = files.ForRelated(ctx, item)
			}
			itemStates, err := statesOf(ofItem, shown, denied, item)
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

// A layout that the hidden entries leave empty goes too.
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

func deniedEntries(ctx context.Context, entries []bind.Entry) (map[string]bool, error) {
	denied := map[string]bool{}
	for _, entry := range entries {
		if entry.VisibleFor == nil {
			continue
		}
		visible, err := entry.VisibleFor.Allows(ctx)
		if err != nil {
			return nil, err
		}
		if !visible {
			denied[entry.Name] = true
		}
	}

	return denied, nil
}

func (e *RepeatableEntry) bindItems(probe *bind.Probe, place bind.EntryPlace) (bound, error) {
	b, err := e.bind(probe, place)
	if b.relation != nil && b.relation.Kind != "has_many" && b.relation.Kind != "belongs_to_many" {
		err = errors.Join(err, fmt.Errorf("the %s relationship is a %s, whose records a repeatable entry doesn't list: repeat a has_many or a belongs_to_many", b.relation.Name, b.relation.Kind))
	}

	return b, err
}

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
	var shown []bind.Entry
	for _, entry := range entries {
		if denied[entry.Name] || entry.IsHiddenOn(schema.OperationView) || entry.VisibleOn != nil && !entry.VisibleOn(item) {
			continue
		}
		shown = append(shown, entry)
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
			location, err := entry.URL(ctx, item)
			if err != nil {
				problems = append(problems, err)
			} else if location != "" {
				states.URLs[entry.Name] = location
			}
		}
	}

	problems = append(problems, bind.WriteEntryMaxValues(states.Values, shown, item, attributes), bind.WriteEntryCurrencies(states.Values, shown, item), bind.WriteEntryStates(ctx, states.Values, shown, item))

	return states, errors.Join(problems...)
}

// TableColumn is a column of a RepeatableEntry's table, which heads the
// cells of one of its entries.
type TableColumn struct {
	column   schema.RepeatableEntryColumn
	labelKey *i18n.Label
}

// NewTableColumn returns a column headed by label.
func NewTableColumn[T i18n.Words](label T) *TableColumn {
	words, key := messages.WordsOf(label)

	return &TableColumn{column: schema.RepeatableEntryColumn{Label: words}, labelKey: key}
}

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
