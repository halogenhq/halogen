package bind

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"iter"
	"reflect"
	"strconv"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

// Items are the items of a list field, a repeater's or a builder's, or the
// one item of a layout over a related record: the forms that they fill, which
// a write validates each item with, by its own values, and reports its errors
// under its path, such as speakers.1.name, sections.2.data.title or
// customer.email.
type Items struct {
	// One is whether the field holds one item, an object, in place of a list.
	One bool
	// Kinds are the kinds of item: a repeater's one, which names no block,
	// or a builder's types of block, in order.
	Kinds []ItemKind
	// Blocks is whether each item is a builder's block, { "type", "data" },
	// whose data the form of its type fills.
	Blocks bool
	// Start is how many items a form without a value starts a repeater with.
	Start int
	// MaxItems is the most items that a repeater takes, or nil for any.
	MaxItems *int
	// MaxItemsForProcessing is how many items a write reads at most, past
	// which it fails with a 413 before any item is read, or nil for any.
	MaxItemsForProcessing *int
}

// ItemKind is a kind of item of a list: the form that its values fill.
type ItemKind struct {
	// Block is the type of a builder's block, "" for a repeater's item.
	Block string
	// Label is the block's label, which an error over the list names in the
	// request's locale.
	Label i18n.Label
	// MaxItems is how many blocks of the type the list takes at most, or nil
	// for any.
	MaxItems *int
	// Inputs are the fields of the kind's form.
	Inputs []Input
}

// In returns the items that value, the decoded JSON of the field column,
// holds, each by its path: column.0 in a list, and column itself where it
// holds one.
func (i *Items) In(column string, value any) iter.Seq2[string, any] {
	return func(yield func(path string, item any) bool) {
		if i.One {
			if value != nil {
				yield(column, value)
			}
			return
		}
		list, _ := value.([]any)
		for index, item := range list {
			if !yield(column+"."+strconv.Itoa(index), item) {
				return
			}
		}
	}
}

// Kind returns the kind of item that block names, "" for a repeater's.
func (i *Items) Kind(block string) (*ItemKind, bool) {
	for k := range i.Kinds {
		if i.Kinds[k].Block == block {
			return &i.Kinds[k], true
		}
	}

	return nil, false
}

// Item is an item of a list once its values passed its form's rules: its
// kind, and its values bound to the wire of its kind's inputs, a pointer to
// a struct of a field per input, of which the item writes Written. Key is
// the key of the related record that the item carries, as text, or "".
type Item struct {
	Key     string
	Kind    *ItemKind
	Wire    reflect.Value
	Written []int
}

// ItemProbeOf returns a probe of an item of a list, a struct of type t
// that a JSON column holds, whose value ProbeValue gives the list's form
// function. Its fields are named by their JSON names, as the item's values
// are, since an item is no row of a table.
func ItemProbeOf(t reflect.Type) *Probe {
	value := reflect.New(t)
	if t.Kind() == reflect.Struct {
		allocateRelated(value.Elem())
		allocateLists(value.Elem())
	}

	return itemProbe(value)
}

// ItemProbeOver returns a probe of item, a pointer to an item of a list,
// whose fields a related record's columns name, or else their JSON names.
func ItemProbeOver(item any, isRecord bool) *Probe {
	if isRecord {
		return ProbeOf(item)
	}

	return itemProbe(reflect.ValueOf(item))
}

func itemProbe(value reflect.Value) *Probe {
	t := value.Type().Elem()
	probe := &Probe{value: value, model: t}
	if t.Kind() != reflect.Struct {
		return probe
	}
	for _, field := range reflect.VisibleFields(t) {
		if !field.IsExported() || field.Anonymous {
			continue
		}
		name, _, _ := strings.Cut(field.Tag.Get("json"), ",")
		switch name {
		case "-":
			continue
		case "":
			name = field.Name
		}
		probe.fields = append(probe.fields, db.Field{Column: name, Index: field.Index})
	}

	return probe
}

// Holds reports whether ptr points into the probe's value.
func (p *Probe) Holds(ptr any) bool {
	target := reflect.ValueOf(ptr)
	if target.Kind() != reflect.Pointer {
		return false
	}
	start := p.value.Pointer()

	return target.Pointer() >= start && target.Pointer() < start+p.model.Size()
}

// List resolves list, a pointer to a slice of items: the relationship of a
// has-many repeater, or the list of a JSON column, which may be the V of a
// db.JSON. It returns the name of the field that repeats it.
func (p *Probe) List(list any) (name string, isRelation bool, err error) {
	for _, probe := range []*Probe{p, p.extra} {
		if name, ok := probe.jsonList(reflect.ValueOf(list)); ok {
			return name, false, nil
		}
	}
	found, err := p.Relation(list)
	if err != nil {
		return "", false, err
	}
	if found.Kind != "has_many" {
		return "", false, fmt.Errorf("the %s relationship is a %s: Items reads the items of a NewHasManyRepeater or a NewRepeater", found.Name, found.Kind)
	}

	return found.Name, true, nil
}

func (p *Probe) jsonList(list reflect.Value) (string, bool) {
	if p == nil {
		return "", false
	}
	for _, field := range p.fields {
		value, err := p.value.Elem().FieldByIndexErr(field.Index)
		if err != nil {
			continue
		}
		if value.Kind() == reflect.Pointer && !value.IsNil() {
			value = value.Elem()
		}
		if value.Addr().UnsafePointer() != list.UnsafePointer() {
			continue
		}
		// The V of a db.JSON is its only field, at its own address.
		if t := value.Type(); t == list.Type().Elem() || holdsList(t) && t.Field(0).Type == list.Type().Elem() {
			return field.Column, true
		}
	}

	return "", false
}

// ProbeValue returns the value of probe, a probe of an I, which its fields
// point into.
func ProbeValue[I any](probe *Probe) *I {
	return probe.value.Interface().(*I)
}

// Content is what an editor's field holds beside its value: how its column
// holds the content, which its attachments are images of, the rules that a
// rich editor's saves keep, with its custom blocks, and the records its
// mentions search.
type Content struct {
	Format   richtext.Format
	Rules    *richtext.Rules
	Mentions *Mentions
	// Collaborative is whether the users who may edit a record write the
	// editor together, in a draft that a save takes.
	Collaborative bool
}

// Block returns the custom block of the editor whose ID is id, when it has
// a form that its modal shows.
func (c *Content) Block(id string) (EditorBlock, bool) {
	if c.Rules == nil {
		return nil, false
	}
	block, ok := c.Rules.Block(id)
	if !ok {
		return nil, false
	}
	formed, ok := block.(EditorBlock)

	return formed, ok
}

// EditorBlock is a rich editor's custom block with the form that its modal
// shows, which the editor's routes answer, validate and preview.
type EditorBlock interface {
	richcontent.Block
	// BlockForm returns the block's form for the request on ctx, with the
	// options of its selects.
	BlockForm(ctx context.Context) (schema.Form, error)
	// BlockConfig validates values, the form's by field, and returns the
	// config that they make, as the block writes it, or the framework's 422.
	BlockConfig(ctx context.Context, values map[string]jsontext.Value) (jsontext.Value, error)
	// Preview returns what the editor shows of the block whose config is
	// config.
	Preview(ctx context.Context, config jsontext.Value) (string, error)
}

// Mentions are the records that a rich editor's mentions search: the
// model, whose resource in the panel serves them, and its records that a
// search finds, labelled by their title column.
type Mentions struct {
	Model   reflect.Type
	Records Records
}
