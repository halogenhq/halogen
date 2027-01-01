package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strconv"
	"time"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// State is the state of a form as the browser holds it when one of its live
// fields changes, which the field's AfterStateUpdated reads and changes: the
// values of the fields that the user may see, by the pointers into the
// model that the form's function receives, and how the page shows each
// field.
//
// What the hook changes is what the page shows: the save validates by the
// fields' own rules and expressions, which the server evaluates again. A
// field that a save must leave out or require takes VisibleWhen,
// DisabledWhen or RequiredWhen, and a hook sets the values that they read.
type State struct {
	operation schema.Operation
	probe     *bind.Probe
	level     *level
	items     []heldItem
	problems  []error
}

// A level is the form itself, or an item of a list of another that
// [State.Items] read.
type level struct {
	in     *heldList
	values map[string]jsontext.Value
	// The repeaters that the user sees, and those that were read.
	shapes map[string]bind.StateList
	lists  map[string]*heldList
	set    map[string]bool
	fields map[string]schema.FieldPatch
}

type heldList struct {
	of    *level
	items []*level
	// The place of each item in the state that the browser sent, which an
	// added one has none of, and how many items that holds.
	sent     map[*level]int
	length   int
	isLocked bool
}

type heldItem struct {
	probe *bind.Probe
	level *level
}

func newState(probe *bind.Probe, held bind.FormState) *State {
	return &State{operation: held.Operation, probe: probe, level: newLevel(nil, held.Values, held.Lists)}
}

func newLevel(in *heldList, values map[string]jsontext.Value, shapes map[string]bind.StateList) *level {
	return &level{in: in, values: values, shapes: shapes, lists: map[string]*heldList{}, set: map[string]bool{}, fields: map[string]schema.FieldPatch{}}
}

// The value of name, after what the hook changed in its items.
func (l *level) value(name string) (jsontext.Value, bool) {
	if list, ok := l.lists[name]; ok {
		listed := make([]map[string]jsontext.Value, len(list.items))
		for i, item := range list.items {
			listed[i] = item.values
			for nested := range item.lists {
				item.values[nested], _ = item.value(nested)
			}
		}
		if data, err := json.Marshal(listed); err == nil {
			l.values[name] = data
		}
	}
	raw, ok := l.values[name]

	return raw, ok
}

func (l *level) isIn(list *heldList) bool {
	return l.in != nil && (l.in == list || l.in.of.isIn(list))
}

func (l *level) isUnder(item *level) bool {
	return l == item || l.in != nil && l.in.of.isUnder(item)
}

// What the hook changed in the level, whose fields' paths start with path.
func (l *level) patch(path string, patch *schema.FormStatePatch) {
	for name := range l.set {
		patch.State[path+name], _ = l.value(name)
	}
	for name, field := range l.fields {
		patch.Fields[path+name] = field
	}
	for name, list := range l.lists {
		changed := schema.FormStatePatch{State: patch.State, Fields: patch.Fields, Items: patch.Items}
		if l.set[name] {
			// A list that was set whole goes whole.
			changed.State, changed.Items = map[string]jsontext.Value{}, map[string][]*int{}
		}
		if from, ok := list.from(); ok {
			changed.Items[path+name] = from
		}
		for i, item := range list.items {
			item.patch(path+name+"."+strconv.Itoa(i)+".", &changed)
		}
	}
}

// Where each item comes from, unless the list holds those that it did.
func (l *heldList) from() ([]*int, bool) {
	from := make([]*int, len(l.items))
	changed := len(l.items) != l.length
	for i, item := range l.items {
		if place, ok := l.sent[item]; ok {
			from[i] = &place
		}
		changed = changed || from[i] == nil || *from[i] != i
	}

	return from, changed
}

func (s *State) patch() schema.FormStatePatch {
	patch := schema.FormStatePatch{State: map[string]jsontext.Value{}, Fields: map[string]schema.FieldPatch{}, Items: map[string][]*int{}}
	s.level.patch("", &patch)

	return schema.FormStatePatch{State: orNil(patch.State), Fields: orNil(patch.Fields), Items: orNil(patch.Items)}
}

// An empty map would tell that the hook changed what it didn't.
func orNil[V any](entries map[string]V) map[string]V {
	if len(entries) == 0 {
		return nil
	}

	return entries
}

// Operation returns the page that the form is on: the create page or the
// edit page.
func (s *State) Operation() schema.Operation {
	return s.operation
}

// Get returns the value of field's field, decoded into its column's type,
// and false when the state holds none that the column takes, such as the
// value of a field that the user may not see. A number that the browser
// holds as text, as an input holds it, decodes into a numeric column.
func (s *State) Get[V any](field *V) (V, bool) {
	var value V
	of, column, ok := s.column(field)
	if !ok {
		return value, false
	}
	raw, ok := of.value(column)
	if !ok {
		return value, false
	}
	if !decode(raw, &value) {
		var zero V
		return zero, false
	}

	return value, true
}

func decode(raw jsontext.Value, into any) bool {
	if json.Unmarshal(raw, into) == nil {
		return true
	}
	var text string

	return json.Unmarshal(raw, &text) == nil && json.Unmarshal([]byte(text), into) == nil
}

// Items returns the items of the repeater of list, in their order and after
// what the hooks set, each a record that holds what its fields do. The other
// methods take pointers into them, as a repeater's hook that prices its
// lines and adds them up does:
//
//	form.NewHasManyRepeater(&o.Items).Schema(orderItem).AfterStateUpdated(func(_ context.Context, state *form.State) error {
//		var total int64
//		for _, item := range state.Items(&o.Items) {
//			state.Set(&item.Price, item.Quantity*item.UnitPrice)
//			total += item.Price
//		}
//		state.Set(&o.Total, total)
//		return nil
//	})
//
// list is the relationship of a NewHasManyRepeater, or the list that the
// column of a NewRepeater holds, as &m.Speakers.V of a db.JSON. A field that
// is blank, or that holds what its column doesn't take, is zero, and
// [State.Get] tells it apart. There are none where the user may not see the
// repeater.
func (s *State) Items[R any](list *[]R) []*R {
	held, _, isRelation, ok := s.list(list)
	if !ok {
		return nil
	}
	items := make([]*R, len(held.items))
	for i, item := range held.items {
		items[i] = new(R)
		s.hold(items[i], item, isRelation)
	}

	return items
}

// AddItem adds an item at the end of list, which [State.Items] takes too, and
// returns it, for the other methods to fill:
//
//	if line, ok := state.AddItem(&o.Items); ok {
//		state.Set(&line.ProductID, product.ID)
//	}
//
// It starts at its fields' defaults, as an item that the user adds does, and
// the user sees it at once. AddItem returns false where the list already
// holds its repeater's MaxItems, or the user may not change it.
func (s *State) AddItem[R any](list *[]R) (*R, bool) {
	held, name, isRelation, ok := s.list(list)
	if !ok {
		return nil, false
	}
	shape, ok := held.of.shapes[name]
	if !ok || shape.IsLocked || shape.MaxItems != nil && len(held.items) >= *shape.MaxItems {
		return nil, false
	}
	added := newLevel(held, maps.Clone(shape.Start), shape.Lists)
	held.items = append(held.items, added)
	item := new(R)
	s.hold(item, added, isRelation)

	return item, true
}

// RemoveItem removes item, which [State.Items] or [State.AddItem] returned,
// from its list, as a repeater's hook that drops its blank lines does:
//
//	for _, line := range state.Items(&o.Items) {
//		if line.Quantity == 0 {
//			state.RemoveItem(line)
//		}
//	}
//
// The save checks what the user may delete and the repeater's MinItems, as
// it does for an item that the user deletes. A list that the user may not
// change keeps its items.
func (s *State) RemoveItem[R any](item *R) {
	at, _ := s.holding(item)
	if at.in == nil {
		s.problems = append(s.problems, fmt.Errorf("the form's state holds no such item, a %T", item))
		return
	}
	if at.in.isLocked {
		return
	}
	at.in.items = slices.DeleteFunc(at.in.items, func(other *level) bool { return other == at })
	s.items = slices.DeleteFunc(s.items, func(held heldItem) bool { return held.level.isUnder(at) })
}

func (s *State) list(ptr any) (held *heldList, name string, isRelation, ok bool) {
	of, probe := s.holding(ptr)
	name, isRelation, err := probe.List(ptr)
	if err != nil {
		s.problems = append(s.problems, fmt.Errorf("the items of the form's state: %w", err))
		return nil, "", false, false
	}
	if held, ok := of.lists[name]; ok {
		return held, name, isRelation, true
	}
	var listed []map[string]jsontext.Value
	raw, shown := of.values[name]
	shape, repeats := of.shapes[name]
	if !shown && !repeats || len(raw) > 0 && json.Unmarshal(raw, &listed) != nil {
		return nil, "", false, false
	}
	held = &heldList{of: of, sent: map[*level]int{}, length: len(listed), isLocked: shape.IsLocked}
	for i, values := range listed {
		if values == nil {
			values = map[string]jsontext.Value{}
		}
		item := newLevel(held, values, shape.Lists)
		held.items = append(held.items, item)
		held.sent[item] = i
	}
	of.lists[name] = held

	return held, name, isRelation, true
}

// The fields of item, a pointer to a struct, hold what those of the level do,
// and name them from now on.
func (s *State) hold(item any, of *level, isRelation bool) {
	probe, record := bind.ItemProbeOver(item, isRelation), reflect.ValueOf(item).Elem()
	for name := range of.values {
		raw, _ := of.value(name)
		column, ok := probe.Column(name)
		if !ok {
			continue
		}
		if value := reflect.New(column.Type); decode(raw, value.Interface()) {
			record.FieldByIndex(column.Index).Set(value.Elem())
		}
	}
	s.items = append(s.items, heldItem{probe: probe, level: of})
}

// Set sets the value of field's field, which the page shows as if the user
// had entered it. The field of an item that Items returned holds the value
// too.
func (s *State) Set[V any](field *V, value V) {
	of, column, ok := s.column(field)
	if !ok {
		return
	}
	data, err := json.Marshal(value)
	if err != nil {
		s.problems = append(s.problems, fmt.Errorf("the value set in the %s field: %w", column, err))
		return
	}
	if replaced, ok := of.lists[column]; ok {
		// The whole list replaces its items, with what the hook changed in them.
		delete(of.lists, column)
		s.items = slices.DeleteFunc(s.items, func(item heldItem) bool { return item.level.isIn(replaced) })
	}
	of.values[column], of.set[column] = data, true
	if of != s.level {
		*field = value
	}
}

// SetOptions replaces the options that field's select offers. The save
// still checks the choice against the select's own options, so these narrow
// them.
func (s *State) SetOptions[V any](field *V, options ...schema.SelectOption) {
	s.change(field, func(patch *schema.FieldPatch) {
		patch.Options = append([]schema.SelectOption{}, options...)
	})
}

// SetHidden hides field's field from the page, or shows it again, whatever
// its schema says. Its expressions still hide it while they hold.
func (s *State) SetHidden[V any](field *V, hidden bool) {
	s.change(field, func(patch *schema.FieldPatch) { patch.Hidden = &hidden })
}

// SetRequired shows field's field required on the page, or not. Its rules
// and expressions still require it on the save.
func (s *State) SetRequired[V any](field *V, required bool) {
	s.change(field, func(patch *schema.FieldPatch) { patch.Required = &required })
}

// SetDisabled shows field's field disabled on the page, or not, so that it
// submits nothing while disabled. Its schema and expressions still disable
// it.
func (s *State) SetDisabled[V any](field *V, disabled bool) {
	s.change(field, func(patch *schema.FieldPatch) { patch.Disabled = &disabled })
}

func (s *State) change(field any, set func(patch *schema.FieldPatch)) {
	of, column, ok := s.column(field)
	if !ok {
		return
	}
	patch := of.fields[column]
	set(&patch)
	of.fields[column] = patch
}

func (s *State) column(field any) (*level, string, bool) {
	of, probe := s.holding(field)
	column, err := probe.Resolve(field)
	if err != nil {
		s.problems = append(s.problems, fmt.Errorf("a field of the form's state: %w", err))
		return nil, "", false
	}

	return of, column.Column, true
}

func (s *State) holding(ptr any) (*level, *bind.Probe) {
	for _, item := range s.items {
		if item.probe.Holds(ptr) {
			return item.level, item.probe
		}
	}

	return s.level, s.probe
}

type live struct {
	onBlur   bool
	debounce time.Duration
}

// Live sends the form's state for the field's AfterStateUpdated as its
// value changes, at once, which a field with one does unless told
// otherwise.
func (f *field[Self]) Live() Self {
	f.live = live{}

	return f.self
}

// LiveOnBlur sends the form's state for the field's AfterStateUpdated once
// the user leaves the field, rather than as they type.
func (f *field[Self]) LiveOnBlur() Self {
	f.live = live{onBlur: true}

	return f.self
}

// LiveDebounced sends the form's state for the field's AfterStateUpdated
// once its value has stopped changing for delay, as in
// LiveDebounced(500 * time.Millisecond).
func (f *field[Self]) LiveDebounced(delay time.Duration) Self {
	f.live = live{debounce: delay}

	return f.self
}

// AfterStateUpdated runs hook on the server each time the user changes the
// field, with the form's state as the browser holds it, without writing the
// record. hook reads and sets the other fields' values by their pointers
// into the model that the form's function receives, and changes how the
// page shows them:
//
//	form.NewSelect(&m.VenueID).Relationship(&m.Venue, &m.Venue.Name).AfterStateUpdated(func(ctx context.Context, state *form.State) error {
//		venue, ok := state.Get(&m.VenueID)
//		if !ok || venue == nil {
//			return nil
//		}
//		found, err := model.Find[models.Venue](ctx, *venue)
//		if err != nil {
//			return err
//		}
//		state.Set(&m.Capacity, found.Capacity)
//		return nil
//	})
//
// The page merges what it changed, and drops an answer that a later change
// overtook. The field sends the state as its value changes, unless
// LiveOnBlur or LiveDebounced says otherwise. The request is authorized as a
// save of the page is: the policy's Create, or its Update of the record, and
// the fields' VisibleFor and EditableFor. hook reads only the fields that
// the user may see, and sets only those that they may change and those that
// are ReadOnly, which a save leaves out all the same.
//
// The hook of a repeater runs after each change of its items, and after their
// own hooks, and reads them with [State.Items], into which it sets their
// fields as the form's own. [State.AddItem] and [State.RemoveItem] change
// which items the list holds.
func (f *field[Self]) AfterStateUpdated(hook func(ctx context.Context, state *State) error) Self {
	f.afterStateUpdated = hook

	return f.self
}

func (l live) wire(hooked bool) *schema.LiveField {
	if !hooked {
		return nil
	}
	field := &schema.LiveField{}
	if l.onBlur {
		field.OnBlur = new(true)
	}
	if l.debounce > 0 {
		field.Debounce = new(l.debounce.Milliseconds())
	}

	return field
}

func stateUpdated(probe *bind.Probe, hook func(ctx context.Context, state *State) error) func(context.Context, bind.FormState) (schema.FormStatePatch, error) {
	if hook == nil {
		return nil
	}

	return func(ctx context.Context, held bind.FormState) (schema.FormStatePatch, error) {
		return runState(ctx, probe, held, hook)
	}
}
