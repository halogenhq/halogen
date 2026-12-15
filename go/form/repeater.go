package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// itemForm is the form that the items of a list fill, over the type of
// item that its function receives a probe of.
type itemForm struct {
	item       reflect.Type
	components func(probe *bind.Probe) []Component
	columns    schema.Responsive[int]
}

// newItemForm returns the form of the items of type I that build lays out.
func newItemForm[I any](build func(item *I) []Component) itemForm {
	return itemForm{
		item: reflect.TypeFor[I](),
		components: func(probe *bind.Probe) []Component {
			return build(bind.ProbeValue[I](probe))
		},
		columns: grid.Columns(1),
	}
}

// boundItems is an item form once it is bound: its components, what each
// request gives them, and the inputs of its fields.
type boundItems struct {
	components  []schema.Component
	adjustments []bind.Adjustment
	inputs      []bind.Input
}

// shown returns the components of the items for the request on ctx, such as
// their labels from a catalog in its locale.
func (b boundItems) shown(ctx context.Context) ([]schema.Component, error) {
	form, err := bind.Adjust(ctx, b.adjustments, schema.Form{Components: b.components})

	return form.Components, err
}

// bind binds the item form over a probe of its items, inside the list
// whose problems name it as what.
func (f itemForm) bind(what string) (boundItems, error) {
	probe := bind.ItemProbeOf(f.item)
	adjusting := &adjusting{}
	components, inputs, err := bindChildren(probe, visibility{adjusting: adjusting}, what, f.components(probe))
	adjustments, components, placeErr := adjusting.placed(components)
	problems := append([]error{err, placeErr}, namesProblems(inputs, what)...)
	if slices.ContainsFunc(adjustments, func(adjustment bind.Adjustment) bool { return adjustment.VisibleFor != nil }) {
		problems = append(problems, fmt.Errorf("%s can't hold a layout with a VisibleFor, which only a form's own components take", what))
	}
	if actions := probe.TakeFormActions(); len(actions) > 0 {
		problems = append(problems, fmt.Errorf("%s can't show the form action %s: only a form's own fields and components can", what, actions[0].Schema.Name))
	}
	for _, input := range inputs {
		switch {
		case input.Unique:
			problems = append(problems, fmt.Errorf("the %s field of %s can't be unique, which only a model's column can be", input.Field.Column, what))
		case input.FillOnCreate != nil:
			problems = append(problems, fmt.Errorf("the %s field of %s can't fill on create, which only a form's own fields do", input.Field.Column, what))
		}
	}

	return boundItems{components: components, adjustments: adjustments, inputs: inputs}, errors.Join(problems...)
}

// listCounts are the counts of a list's items that a repeater and a
// builder share.
type listCounts struct {
	minItems   int
	maxItems   int
	processing int
}

// list are the settings that a repeater and a builder share.
type list struct {
	listCounts
	addActionLabel             string
	addActionAlignment         schema.Alignment
	addBetween                 bool
	withoutAdding              bool
	withoutDeleting            bool
	withoutReordering          bool
	reorderableWithButtons     bool
	requiresDeleteConfirmation bool
	cloneable                  bool
	collapsible                bool
	collapsed                  bool
}

// listRules returns the list's own rules: its count to process, its being a
// list, and its least and most items.
func (l list) listRules() []validation.Rule {
	var own []validation.Rule
	if l.processing > 0 {
		own = append(own, itemsCap{max: l.processing})
	}
	own = append(own, rule.List)
	if l.minItems > 0 {
		own = append(own, rule.Min(l.minItems))
	}
	if l.maxItems > 0 {
		own = append(own, rule.Max(l.maxItems))
	}

	return own
}

// Repeater is a field that repeats a form for each item of a JSON column
// of a list of structs, such as a db.JSON[[]Speaker]. The items show as
// cards, the rows of a table, or simple, as their one field each. A save
// validates each item with its form, over its own values, and reports an
// item's errors under its path, such as speakers.1.name; the items are
// written whole, so a field of the item that the form doesn't hold takes
// its zero value.
type Repeater struct {
	field[*Repeater]
	list
	textKeys

	// itemProps returns the items' form and their table's headers as each
	// request shows them.
	itemProps func(ctx context.Context) (map[string]any, error)

	items         *itemForm
	simple        bool
	table         []*TableColumn
	compact       bool
	grid          *schema.Responsive[int]
	defaultItems  int
	itemLabel     func(probe *bind.Probe) (bind.Field, error)
	itemNumbers   bool
	withoutTrunc  bool
	extraActions  func(probe *bind.Probe) []Action
	problems      []error
	columnsSet    bool
	columnsOfItem schema.Responsive[int]
}

// NewRepeater returns a repeater of the items of field, a pointer to a
// field of the probe that the resource's form function receives, a JSON
// column of a list of structs, which starts without any item:
//
//	form.NewRepeater(&m.Speakers).Schema(func(s *models.Speaker) []form.Component {
//		return []form.Component{form.NewTextInput(&s.Name).Required()}
//	})
func NewRepeater[V any](field *V) *Repeater {
	r := &Repeater{list: list{listCounts: listCounts{processing: maxItemsForProcessing}}}
	r.field = newField(r, field)

	return r
}

// Schema sets the form that each item fills: build receives a probe of an
// item, whose fields the item form's fields point to, and lays them out in
// one column unless Columns says otherwise.
func (r *Repeater) Schema[I any](build func(item *I) []Component) *Repeater {
	r.items = new(newItemForm(build))

	return r
}

// Simple makes each item the one field that build returns, which shows
// alone, without a card or a heading, as a list of links reads best. The
// items stay objects of I, as [{ "url": .. }], so that the column keeps its
// type.
func (r *Repeater) Simple[I any](build func(item *I) Component) *Repeater {
	r.simple = true

	return r.Schema(func(item *I) []Component { return []Component{build(item)} })
}

// Table shows the items as the rows of a table, whose columns head the item
// form's components in the same order. Each field's own label then goes to
// screen readers alone.
func (r *Repeater) Table(columns ...*TableColumn) *Repeater {
	r.table = columns

	return r
}

// Columns lays each item's form out in as many of columns as its container
// fits, one unless set.
func (r *Repeater) Columns(columns int) *Repeater {
	r.columnsSet, r.columnsOfItem = true, grid.Columns(columns)

	return r
}

// Compact fits the items into less room: a table's tighter cells, or
// tighter cards.
func (r *Repeater) Compact() *Repeater {
	r.compact = true

	return r
}

// Grid lays the cards of the items out in as many of columns as their
// container fits, rather than one under another.
func (r *Repeater) Grid(columns int) *Repeater {
	r.grid = new(grid.Columns(columns))

	return r
}

// MinItems requires at least count items. A form without a value starts
// with count items.
func (r *Repeater) MinItems(count int) *Repeater {
	r.minItems = count

	return r
}

// DefaultItems starts a form without a value, such as a create page's, with
// count items of the item form's defaults, or MinItems when that is more.
// An edit page shows the record's items, however few.
func (r *Repeater) DefaultItems(count int) *Repeater {
	r.defaultItems = count

	return r
}

// MaxItems allows at most count items. The renderer stops offering to add
// one once there are count.
func (r *Repeater) MaxItems(count int) *Repeater {
	r.maxItems = count

	return r
}

// MaxItemsForProcessing reads at most count items, 500 unless set: a save
// with more fails with a 413 before any item is read.
func (r *Repeater) MaxItemsForProcessing(count int) *Repeater {
	r.processing = count

	return r
}

// WithoutMaxItemsForProcessing reads every item that a save sends.
func (r *Repeater) WithoutMaxItemsForProcessing() *Repeater {
	r.processing = 0

	return r
}

// ItemLabel labels each item by the value of the field that field returns
// of the item:
//
//	form.NewRepeater(&m.Speakers).ItemLabel(func(s *models.Speaker) *string { return &s.Name })
func (r *Repeater) ItemLabel[I, V any](field func(item *I) *V) *Repeater {
	r.itemLabel = func(probe *bind.Probe) (bind.Field, error) {
		return probe.Resolve(field(bind.ProbeValue[I](probe)))
	}

	return r
}

// ItemNumbers starts each item's heading with its position in the list.
func (r *Repeater) ItemNumbers() *Repeater {
	r.itemNumbers = true

	return r
}

// WithoutItemLabelTruncation lets a long heading of an item wrap rather than
// cut it to one line.
func (r *Repeater) WithoutItemLabelTruncation() *Repeater {
	r.withoutTrunc = true

	return r
}

// AddActionLabel sets the label of the button that adds an item.
func (r *Repeater) AddActionLabel[T i18n.Words](label T) *Repeater {
	var key *i18n.Label
	r.addActionLabel, key = i18n.WordsOf(label)
	r.set("addActionLabel", key)

	return r
}

// AddActionAlignment sets where the button that adds an item sits under the
// list.
func (r *Repeater) AddActionAlignment(alignment schema.Alignment) *Repeater {
	r.addActionAlignment = alignment

	return r
}

// AddBetween offers a button between two items that adds one there.
func (r *Repeater) AddBetween() *Repeater {
	r.addBetween = true

	return r
}

// WithoutAdding doesn't let the user add items.
func (r *Repeater) WithoutAdding() *Repeater {
	r.withoutAdding = true

	return r
}

// WithoutDeleting doesn't let the user delete items.
func (r *Repeater) WithoutDeleting() *Repeater {
	r.withoutDeleting = true

	return r
}

// WithoutReordering doesn't let the user move items.
func (r *Repeater) WithoutReordering() *Repeater {
	r.withoutReordering = true

	return r
}

// ReorderableWithButtons gives each item buttons that move it up and down
// too.
func (r *Repeater) ReorderableWithButtons() *Repeater {
	r.reorderableWithButtons = true

	return r
}

// RequiresDeleteConfirmation asks the user to confirm before an item is
// deleted.
func (r *Repeater) RequiresDeleteConfirmation() *Repeater {
	r.requiresDeleteConfirmation = true

	return r
}

// ExtraItemActions adds the actions that actions returns of the item to
// each item, beside its own buttons, which the browser runs on the item's
// values:
//
//	form.NewRepeater(&m.Speakers).ExtraItemActions(func(s *models.Speaker) []form.Action {
//		return []form.Action{action.NewCopyClientAction("Copy email", &s.Email)}
//	})
func (r *Repeater) ExtraItemActions[I any](actions func(item *I) []Action) *Repeater {
	r.extraActions = func(probe *bind.Probe) []Action {
		return actions(bind.ProbeValue[I](probe))
	}

	return r
}

// Cloneable lets the user add a copy of an item after it.
func (r *Repeater) Cloneable() *Repeater {
	r.cloneable = true

	return r
}

// Collapsible lets the user collapse each item. Items start expanded.
func (r *Repeater) Collapsible() *Repeater {
	r.collapsible = true

	return r
}

// Collapsed makes the items collapsible and starts them collapsed. An item
// expands when one of its fields has an error.
func (r *Repeater) Collapsed() *Repeater {
	r.collapsible, r.collapsed = true, true

	return r
}

func (r *Repeater) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(r.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	problems := slices.Clone(r.problems)
	item, isList := listItem(column.Type)
	switch {
	case r.items == nil:
		problems = append(problems, fmt.Errorf("the %s repeater has no item form: give it one with Schema or Simple", column.Column))
	case !isList:
		problems = append(problems, fmt.Errorf("the %s repeater writes a list of items, which its column, of type %s, can't hold: use a db.JSON[[]%s]", column.Column, column.Type, r.items.item))
	case item != r.items.item:
		problems = append(problems, fmt.Errorf("the %s repeater's items are %s, but its Schema's function takes items of type %s", column.Column, item, r.items.item))
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	items := *r.items
	if r.columnsSet {
		items.columns = r.columnsOfItem
	}
	what := "the " + column.Column + " repeater's items"
	form, err := items.bind(what)
	if err != nil {
		problems = append(problems, err)
	}
	problems = append(problems, r.checkCounts(column.Column))
	if len(r.table) > 0 && len(form.components) != len(r.table) {
		problems = append(problems, fmt.Errorf("the %s repeater's table has %d columns for the %d components of its items", column.Column, len(r.table), len(form.components)))
	}
	r.defaultUnlessSet(reflect.MakeSlice(reflect.SliceOf(item), 0, 0).Interface())
	resolved, err := r.resolve(probe, r.listRules()...)
	if err != nil {
		problems = append(problems, err)
	}
	itemProbe := bind.ItemProbeOf(items.item)
	var itemLabel *string
	if r.itemLabel != nil {
		field, err := r.itemLabel(itemProbe)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s repeater's item label: %w", column.Column, err))
		} else {
			itemLabel = &field.Column
		}
	}
	var extra []schema.FormAction
	var actions []Action
	if r.extraActions != nil {
		actions = r.extraActions(itemProbe)
	}
	for _, action := range actions {
		bound, err := action.BindFormAction(itemProbe)
		switch {
		case err != nil:
			problems = append(problems, fmt.Errorf("the %s repeater's item action: %w", column.Column, err))
		case bound.IsServer():
			problems = append(problems, fmt.Errorf("the %s repeater's item action %s runs on the server: an item's actions run in the browser", column.Column, bound.Schema.Name))
		default:
			extra = append(extra, bound.Schema)
		}
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	repeater := &schema.Repeater{
		FieldBase:          resolved.base,
		Children:           form.components,
		Columns:            items.columns,
		Grid:               r.grid,
		ItemLabel:          itemLabel,
		AddActionLabel:     optional.Of(r.addActionLabel),
		AddActionAlignment: r.addActionAlignment,
		ExtraItemActions:   extra,
	}
	r.flags(&listFlags{
		addBetween: &repeater.AddBetween, withoutAdding: &repeater.WithoutAdding, withoutDeleting: &repeater.WithoutDeleting,
		withoutReordering: &repeater.WithoutReordering, reorderableWithButtons: &repeater.ReorderableWithButtons,
		requiresDeleteConfirmation: &repeater.RequiresDeleteConfirmation, cloneable: &repeater.Cloneable,
		collapsible: &repeater.Collapsible, collapsed: &repeater.Collapsed,
	})
	setFlags(map[**bool]bool{&repeater.ItemNumbers: r.itemNumbers, &repeater.Compact: r.compact, &repeater.Simple: r.simple})
	if r.withoutTrunc {
		repeater.WithoutItemLabelTruncation = new(true)
	}
	for value, count := range map[**int]int{&repeater.MinItems: r.minItems, &repeater.MaxItems: r.maxItems, &repeater.DefaultItems: r.defaultItems} {
		if count > 0 {
			*value = new(count)
		}
	}
	for _, c := range r.table {
		repeater.Table = append(repeater.Table, c.column)
	}
	r.itemProps = func(ctx context.Context) (map[string]any, error) {
		children, err := form.shown(ctx)
		if err != nil {
			return nil, err
		}
		props := map[string]any{"children": children}
		if len(r.table) > 0 {
			columns := slices.Clone(repeater.Table)
			for index, c := range r.table {
				if c.labelKey != nil {
					columns[index].Label = c.labelKey.Message(ctx)
				}
			}
			props["table"] = columns
		}
		return props, nil
	}
	input := resolved.input
	input.Items = &bind.Items{Kinds: []bind.ItemKind{{Inputs: form.inputs}}, MaxItemsForProcessing: r.processing}
	input.Wire, input.Dehydrate = reflect.TypeFor[[]any](), dehydrateItems(column.Type, item, nil)
	input.EditableFor = itemsEditableFor(input.EditableFor, form.inputs)
	component, err := schema.ComponentOf(schema.BuiltinComponent{Repeater: repeater})

	return component, []bind.Input{input}, err
}

// requestOwnProps returns the items' form as each request shows it, which the
// field's requestProps adds.
func (r *Repeater) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	return r.itemProps
}

// checkCounts returns the problem of a list that starts with, or must hold,
// more items than it may hold.
func (r *Repeater) checkCounts(name string) error {
	if r.maxItems > 0 && max(r.minItems, r.defaultItems) > r.maxItems {
		return fmt.Errorf("the %s repeater starts with %d items, but holds at most %d", name, max(r.minItems, r.defaultItems), r.maxItems)
	}

	return nil
}

// listFlags are where a list's schema takes its flags.
type listFlags struct {
	addBetween, withoutAdding, withoutDeleting, withoutReordering, reorderableWithButtons **bool
	requiresDeleteConfirmation, cloneable, collapsible, collapsed                         **bool
}

// flags writes the list's flags, each that differs from its default.
func (l list) flags(into *listFlags) {
	setFlags(map[**bool]bool{
		into.addBetween: l.addBetween, into.reorderableWithButtons: l.reorderableWithButtons,
		into.requiresDeleteConfirmation: l.requiresDeleteConfirmation, into.cloneable: l.cloneable,
		into.collapsible: l.collapsible, into.collapsed: l.collapsed,
		into.withoutAdding: l.withoutAdding, into.withoutDeleting: l.withoutDeleting,
		into.withoutReordering: l.withoutReordering,
	})
}

// listItem returns the type of the items of t, a db.JSON column of a list
// or a pointer to one.
func listItem(t reflect.Type) (reflect.Type, bool) {
	inner, ok := bind.JSONValue(valueType(t))
	if !ok || inner.Kind() != reflect.Slice {
		return nil, false
	}

	return inner.Elem(), true
}

// itemsEditableFor returns the check of whether a user may change a list:
// its own, and since a JSON list is written whole, whether they may see and
// change each of its items' fields, so that a list with an item field
// hidden from them, or read-only for them, is read-only.
func itemsEditableFor(own func(ctx context.Context) (bool, error), inputs []bind.Input) func(ctx context.Context) (bool, error) {
	checks := []func(ctx context.Context) (bool, error){own}
	for _, input := range inputs {
		checks = append(checks, input.VisibleFor, input.EditableFor)
	}

	return allowedBy(checks...)
}

// dehydrateItems writes a list's bound items, each a [bind.Item], into its
// column, of type column, whose items are item: each item takes the values
// of the fields that it sent, and for a builder's block, its type and its
// data, which block, a builder's, writes.
func dehydrateItems(column, item reflect.Type, block func(written bind.Item, into reflect.Value) error) func(wire, value reflect.Value) error {
	return func(wire, value reflect.Value) error {
		if wire.IsNil() && isNullable(column) {
			value.SetZero()
			return nil
		}
		items := reflect.MakeSlice(reflect.SliceOf(item), 0, wire.Len())
		for i := range wire.Len() {
			bound, ok := wire.Index(i).Interface().(bind.Item)
			if !ok {
				return fmt.Errorf("item %d of the list wasn't validated", i)
			}
			into := reflect.New(item).Elem()
			if block != nil {
				if err := block(bound, into); err != nil {
					return err
				}
			} else if err := writeItem(bound, into); err != nil {
				return err
			}
			items = reflect.Append(items, into)
		}
		target := value
		if isNullable(column) {
			value.Set(reflect.New(column.Elem()))
			target = value.Elem()
		}
		target.FieldByName("V").Set(items)
		return nil
	}
}

// writeItem writes the values of the fields that bound, an item, sent into
// into, a value of its type.
func writeItem(bound bind.Item, into reflect.Value) error {
	for _, i := range bound.Written {
		input := bound.Kind.Inputs[i]
		value, field := bound.Wire.Elem().Field(i), into.FieldByIndex(input.Field.Index)
		if input.Dehydrate != nil {
			if err := input.Dehydrate(value, field); err != nil {
				return fmt.Errorf("the item's %s: %w", input.Field.Column, err)
			}
			continue
		}
		field.Set(value)
	}

	return nil
}

// TableColumn is a column of a [Repeater]'s table, which heads the cells
// of the item form's component in the same place.
type TableColumn struct {
	column   schema.RepeaterColumn
	labelKey *i18n.Label
}

// NewTableColumn returns a column headed label: words, or a catalog's label,
// which reads in the request's locale.
func NewTableColumn[T i18n.Words](label T) *TableColumn {
	words, key := i18n.WordsOf(label)

	return &TableColumn{column: schema.RepeaterColumn{Label: words}, labelKey: key}
}

// HiddenHeaderLabel hides the header from sight, which screen readers still
// read out.
func (c *TableColumn) HiddenHeaderLabel() *TableColumn {
	c.column.HiddenHeaderLabel = new(true)

	return c
}

// MarkAsRequired gives the header the required mark.
func (c *TableColumn) MarkAsRequired() *TableColumn {
	c.column.Required = new(true)

	return c
}

// WrapHeader lets a long header wrap onto more lines.
func (c *TableColumn) WrapHeader() *TableColumn {
	c.column.WrapHeader = new(true)

	return c
}

// Alignment aligns the header and its cells.
func (c *TableColumn) Alignment(alignment schema.Alignment) *TableColumn {
	c.column.Alignment = alignment

	return c
}

// Width sets the column's width, a CSS length.
func (c *TableColumn) Width(width string) *TableColumn {
	c.column.Width = &width

	return c
}
