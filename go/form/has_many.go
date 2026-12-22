package form

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
)

// What a repeater of related records has beside any other's: their model,
// the column of their order and the hooks of their writes.
type relationship struct {
	related  reflect.Type
	children func(probe, item *bind.Probe, form boundItems) (*bind.Children, error)

	position    func(probe *bind.Probe) (bind.Field, error)
	recordHooks []recordHook
}

type recordHook struct {
	setter string
	record reflect.Type
	set    func(children *bind.Children)
}

// NewHasManyRepeater returns a repeater of the records of relation, a
// pointer to the field of a has_many relationship of the probe that the
// resource's form function receives. Its Schema is a form of the related
// model, and the field is named for the relationship:
//
//	form.NewHasManyRepeater(&m.AgendaItems).
//		Schema(func(a *models.AgendaItem) []form.Component {
//			return []form.Component{form.NewTextInput(&a.Title).Required()}
//		}).
//		OrderColumn(func(a *models.AgendaItem) *int32 { return &a.Position })
//
// The edit page starts with the record's related records, in the order of
// OrderColumn, else of their keys. A save validates each item as it does any
// repeater's, and writes the related records after the record, in the same
// transaction, through the model's own hooks and events:
//
//   - an item that carries the key of one of the record's related records
//     updates it, and writes nothing when it changes nothing;
//   - any other item, such as a new one or the clone of another, creates a
//     related record, with the record's key as its foreign key;
//   - the related records that no item carries are deleted, unless the
//     repeater is WithoutDeleting.
//
// The policy of the related model's resource decides each create, update and
// delete, and the panel refuses to boot without that resource. A denial
// rolls the whole save back. The hooks AfterCreate, AfterSave, BeforeDelete
// and AfterDelete run in the same transaction.
//
// The items may hold repeaters of their own related records, which a save
// writes right after each item's record. Deleting a related record deletes
// those first, and one whose repeater is WithoutDeleting keeps it, with a
// 403.
//
// A relation manager suits related records that are many, or that need a
// table, a search or actions of their own. A repeater suits a few that make
// sense only with their owner, such as the lines of an order.
func NewHasManyRepeater[R any](relation *[]R) *Repeater {
	r := &Repeater{list: list{listCounts: listCounts{processing: new(maxItemsForProcessing)}, withoutReordering: true}}
	r.field = newField(r, relation)
	r.related = reflect.TypeFor[R]()
	r.column = func(probe *bind.Probe) (bind.Field, error) {
		found, err := probe.Relation(relation)

		return bind.Field{Column: found.Name, Index: found.Index, Type: reflect.TypeFor[[]R]()}, err
	}
	r.children = func(probe, item *bind.Probe, form boundItems) (*bind.Children, error) {
		found, err := probe.Relation(relation)
		if err != nil {
			return nil, err
		}
		if found.Kind != "has_many" {
			return nil, fmt.Errorf("the %s relationship is a %s: a repeater of related records takes a has_many", found.Name, found.Kind)
		}
		children, err := bind.NewChildren(probe.Type(), found)
		if err != nil {
			return nil, err
		}

		return children, r.relate(children, item, form)
	}

	return r
}

// OrderColumn keeps the order of the items of a [NewHasManyRepeater] in the
// column that field returns of the related record, an integer: each save
// writes the positions, from 1, and the edit page lists the records by them.
// The user may then move the items.
func (r *Repeater) OrderColumn[R any, V Position](field func(record *R) *V) *Repeater {
	r.withoutReordering = false
	r.position = func(probe *bind.Probe) (bind.Field, error) {
		if probe.Type() != reflect.TypeFor[R]() {
			return bind.Field{}, fmt.Errorf("its OrderColumn takes a %s, but its records are %s", reflect.TypeFor[R](), probe.Type())
		}

		return probe.Resolve(field(bind.ProbeValue[R](probe)))
	}

	return r
}

// Position is the type of a column that keeps the order of a repeater's
// related records: an integer, or a pointer to one for a nullable column,
// which a save fills.
type Position interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 |
		*int | *int8 | *int16 | *int32 | *int64 | *uint | *uint8 | *uint16 | *uint32 | *uint64
}

// AfterCreate runs hook once a save created a related record from an item of
// a [NewHasManyRepeater], in the save's transaction, which an error rolls
// back.
func (r *Repeater) AfterCreate[R any](hook func(ctx context.Context, record *R) error) *Repeater {
	return onRecord(r, "AfterCreate", hook, func(children *bind.Children) *func(context.Context, any) error { return &children.AfterCreate })
}

// AfterSave runs hook once a save updated a related record from the item
// that carries its key, as AfterCreate runs its own. An item that changes
// nothing runs none.
func (r *Repeater) AfterSave[R any](hook func(ctx context.Context, record *R) error) *Repeater {
	return onRecord(r, "AfterSave", hook, func(children *bind.Children) *func(context.Context, any) error { return &children.AfterSave })
}

// BeforeDelete runs hook before a save deletes a related record that no item
// carries, once the policy allows it, as AfterCreate runs its own.
func (r *Repeater) BeforeDelete[R any](hook func(ctx context.Context, record *R) error) *Repeater {
	return onRecord(r, "BeforeDelete", hook, func(children *bind.Children) *func(context.Context, any) error { return &children.BeforeDelete })
}

// AfterDelete runs hook once a save deleted a related record that no item
// carries, with the record as it was, as AfterCreate runs its own.
func (r *Repeater) AfterDelete[R any](hook func(ctx context.Context, record *R) error) *Repeater {
	return onRecord(r, "AfterDelete", hook, func(children *bind.Children) *func(context.Context, any) error { return &children.AfterDelete })
}

func onRecord[R any](r *Repeater, setter string, hook func(ctx context.Context, record *R) error, of func(children *bind.Children) *func(context.Context, any) error) *Repeater {
	if hook == nil {
		return r
	}
	r.recordHooks = append(r.recordHooks, recordHook{
		setter: setter,
		record: reflect.TypeFor[R](),
		set: func(children *bind.Children) {
			*of(children) = func(ctx context.Context, record any) error { return hook(ctx, rows.As[R](record)) }
		},
	})

	return r
}

func (r *Repeater) relationshipProblems(probe *bind.Probe, name string) []error {
	if r.related != nil {
		if !probe.AllowsChildren() {
			return []error{fmt.Errorf("the %s repeater writes related records, which only a resource's own form, or the items of another NewHasManyRepeater, can", name)}
		}
		return nil
	}
	var problems []error
	if r.position != nil {
		problems = append(problems, fmt.Errorf("the %s repeater has an OrderColumn, but its items keep their order in their JSON column: remove it, or repeat related records with NewHasManyRepeater", name))
	}
	for _, hook := range r.recordHooks {
		problems = append(problems, fmt.Errorf("the %s repeater has the hook %s, but it writes no related record: remove it, or repeat related records with NewHasManyRepeater", name, hook.setter))
	}

	return problems
}

func (r *Repeater) relate(children *bind.Children, item *bind.Probe, form boundItems) error {
	if r.position != nil {
		position, err := r.position(item)
		if err != nil {
			return err
		}
		children.Position = &position
	}
	showIn(children, form)
	for _, hook := range r.recordHooks {
		if hook.record != children.Relation.Related {
			return fmt.Errorf("its %s takes a *%s, but its records are %s", hook.setter, hook.record, children.Relation.Related)
		}
		hook.set(children)
	}

	return nil
}

func showIn(children *bind.Children, form boundItems) {
	children.Inputs = form.inputs
	show := func(column string) {
		if column != "" && !slices.Contains(children.Shown, column) {
			children.Shown = append(children.Shown, column)
		}
	}
	for _, input := range form.inputs {
		if input.Password {
			continue
		}
		show(input.Field.Column)
		if input.Upload != nil {
			show(input.Upload.Names)
		}
	}
	for _, entry := range form.entries {
		show(entry.Name)
	}
}

// The save pairs the related records with the items, and writes of each the fields that its item wrote.
func dehydrateRecords(wire, value reflect.Value) error {
	records := reflect.MakeSlice(value.Type(), wire.Len(), wire.Len())
	for i := range wire.Len() {
		item, ok := wire.Index(i).Interface().(bind.Item)
		if !ok {
			return fmt.Errorf("item %d of the list wasn't validated", i)
		}
		if err := writeItem(item, records.Index(i)); err != nil {
			return err
		}
	}
	value.Set(records)

	return nil
}
