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
	"strings"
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
	patch     schema.FormStatePatch
	problems  []error
}

// A level is the form itself, whose path is empty, or an item of a list that
// [State.Items] read.
type level struct {
	path   string
	values map[string]jsontext.Value
	lists  map[string][]*level
}

type heldItem struct {
	probe *bind.Probe
	level *level
}

func newState(operation schema.Operation, probe *bind.Probe, values map[string]jsontext.Value) *State {
	return &State{operation: operation, probe: probe, level: &level{values: values}}
}

// The value of name, after what the hook set in its items.
func (l *level) value(name string) (jsontext.Value, bool) {
	if items, ok := l.lists[name]; ok {
		listed := make([]map[string]jsontext.Value, len(items))
		for i, item := range items {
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
	of, probe := s.holding(list)
	name, isRelation, err := probe.List(list)
	if err != nil {
		s.problems = append(s.problems, fmt.Errorf("the items of the form's state: %w", err))
		return nil
	}
	levels, ok := of.lists[name]
	if !ok {
		var listed []map[string]jsontext.Value
		if raw := of.values[name]; len(raw) == 0 || json.Unmarshal(raw, &listed) != nil || listed == nil {
			return nil
		}
		for i, values := range listed {
			if values == nil {
				values = map[string]jsontext.Value{}
			}
			levels = append(levels, &level{path: of.path + name + "." + strconv.Itoa(i) + ".", values: values})
		}
		if of.lists == nil {
			of.lists = map[string][]*level{}
		}
		of.lists[name] = levels
	}
	items := make([]*R, len(levels))
	for i, item := range levels {
		items[i] = new(R)
		probe, record := bind.ItemProbeOver(items[i], isRelation), reflect.ValueOf(items[i]).Elem()
		for name := range item.values {
			raw, _ := item.value(name)
			column, ok := probe.Column(name)
			if !ok {
				continue
			}
			if value := reflect.New(column.Type); decode(raw, value.Interface()) {
				record.FieldByIndex(column.Index).Set(value.Elem())
			}
		}
		s.items = append(s.items, heldItem{probe: probe, level: item})
	}

	return items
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
	if _, ok := of.lists[column]; ok {
		s.forget(of, column)
	}
	of.values[column] = data
	if of != s.level {
		*field = value
	}
	if s.patch.State == nil {
		s.patch.State = map[string]jsontext.Value{}
	}
	s.patch.State[of.path+column] = data
}

// The whole list of name replaces its items, with what the hook set in them.
func (s *State) forget(of *level, name string) {
	path := of.path + name + "."
	delete(of.lists, name)
	s.items = slices.DeleteFunc(s.items, func(item heldItem) bool { return strings.HasPrefix(item.level.path, path) })
	maps.DeleteFunc(s.patch.State, func(set string, _ jsontext.Value) bool { return strings.HasPrefix(set, path) })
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
	if s.patch.Fields == nil {
		s.patch.Fields = map[string]schema.FieldPatch{}
	}
	patch := s.patch.Fields[of.path+column]
	set(&patch)
	s.patch.Fields[of.path+column] = patch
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
// fields as the form's own.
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

func stateUpdated(probe *bind.Probe, hook func(ctx context.Context, state *State) error) func(context.Context, schema.Operation, map[string]jsontext.Value) (schema.FormStatePatch, error) {
	if hook == nil {
		return nil
	}

	return func(ctx context.Context, operation schema.Operation, values map[string]jsontext.Value) (schema.FormStatePatch, error) {
		return runState(ctx, probe, operation, values, hook)
	}
}
