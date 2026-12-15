package form

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Builder is a field that edits a list of blocks of several types, each of
// which fills the form of its type, in a JSON column of a list of structs
// that each hold a block's type, under "type", and its data, under "data",
// such as a db.JSON[[]IssueSection]. A save validates each block with its
// type's form, over its own data, and reports a block's errors under its
// path, such as sections.2.data.title.
type Builder struct {
	field[*Builder]
	list
	textKeys

	// blockProps returns the blocks as each request shows them: the labels and
	// the groups that a catalog gives, and the form of each.
	blockProps func(ctx context.Context) (map[string]any, error)

	blocks             []*BuilderBlock
	blockPickerColumns *schema.Responsive[int]
	blockPickerWidth   schema.Width
	searchable         bool
	blockIcons         bool
	withoutNumbers     bool
	withoutTrunc       bool
	blockPreviews      bool
}

// NewBuilder returns a builder of the blocks of field, a pointer to a field
// of the probe that the resource's form function receives, a JSON column of
// a list of structs with a type and a data field, which starts without any
// block:
//
//	form.NewBuilder(&i.Sections).Block(form.NewBuilderBlock("heading", func(h *models.HeadingBlock) []form.Component {
//		return []form.Component{form.NewTextInput(&h.Content).Required()}
//	}))
func NewBuilder[V any](field *V) *Builder {
	b := &Builder{list: list{listCounts: listCounts{processing: maxItemsForProcessing}}}
	b.field = newField(b, field)

	return b
}

// Block adds a type of block, which the picker offers in the order they are
// added.
func (b *Builder) Block(block *BuilderBlock) *Builder {
	b.blocks = append(b.blocks, block)

	return b
}

// MinItems requires at least count blocks.
func (b *Builder) MinItems(count int) *Builder {
	b.minItems = count

	return b
}

// MaxItems allows at most count blocks. The renderer stops offering to add
// one once there are count.
func (b *Builder) MaxItems(count int) *Builder {
	b.maxItems = count

	return b
}

// MaxItemsForProcessing reads at most count blocks, 500 unless set: a save
// with more fails with a 413 before any block is read.
func (b *Builder) MaxItemsForProcessing(count int) *Builder {
	b.processing = count

	return b
}

// WithoutMaxItemsForProcessing reads every block that a save sends.
func (b *Builder) WithoutMaxItemsForProcessing() *Builder {
	b.processing = 0

	return b
}

// AddActionLabel sets the label of the button that adds a block: words, or
// a catalog's label.
func (b *Builder) AddActionLabel[T i18n.Words](label T) *Builder {
	var key *i18n.Label
	b.addActionLabel, key = i18n.WordsOf(label)
	b.set("addActionLabel", key)

	return b
}

// AddActionAlignment sets where the button that adds a block sits under the
// list.
func (b *Builder) AddActionAlignment(alignment schema.Alignment) *Builder {
	b.addActionAlignment = alignment

	return b
}

// AddBetween offers a button between two blocks that adds one there.
func (b *Builder) AddBetween() *Builder {
	b.addBetween = true

	return b
}

// WithoutAdding doesn't let the user add blocks.
func (b *Builder) WithoutAdding() *Builder {
	b.withoutAdding = true

	return b
}

// WithoutDeleting doesn't let the user delete blocks.
func (b *Builder) WithoutDeleting() *Builder {
	b.withoutDeleting = true

	return b
}

// WithoutReordering doesn't let the user move blocks.
func (b *Builder) WithoutReordering() *Builder {
	b.withoutReordering = true

	return b
}

// ReorderableWithButtons gives each block buttons that move it up and down
// too.
func (b *Builder) ReorderableWithButtons() *Builder {
	b.reorderableWithButtons = true

	return b
}

// RequiresDeleteConfirmation asks the user to confirm before a block is
// deleted.
func (b *Builder) RequiresDeleteConfirmation() *Builder {
	b.requiresDeleteConfirmation = true

	return b
}

// Cloneable lets the user add a copy of a block after it.
func (b *Builder) Cloneable() *Builder {
	b.cloneable = true

	return b
}

// Collapsible lets the user collapse each block. Blocks start expanded.
func (b *Builder) Collapsible() *Builder {
	b.collapsible = true

	return b
}

// Collapsed makes the blocks collapsible and starts them collapsed.
func (b *Builder) Collapsed() *Builder {
	b.collapsible, b.collapsed = true, true

	return b
}

// BlockPickerColumns lays the picker of the types of block out in as many of
// columns as it fits, one unless set.
func (b *Builder) BlockPickerColumns(columns int) *Builder {
	b.blockPickerColumns = new(grid.Columns(columns))

	return b
}

// BlockPickerWidth sets how wide the picker of the types of block is at
// most.
func (b *Builder) BlockPickerWidth(width schema.Width) *Builder {
	b.blockPickerWidth = width

	return b
}

// Searchable lets the user filter the picker's types of block by label as
// they type.
func (b *Builder) Searchable() *Builder {
	b.searchable = true

	return b
}

// BlockIcons shows each block's type's icon in its heading, which the
// picker shows anyway.
func (b *Builder) BlockIcons() *Builder {
	b.blockIcons = true

	return b
}

// WithoutBlockNumbers leaves each block's position out of its heading.
func (b *Builder) WithoutBlockNumbers() *Builder {
	b.withoutNumbers = true

	return b
}

// WithoutBlockLabelTruncation lets a long heading of a block wrap rather
// than cut it to one line.
func (b *Builder) WithoutBlockLabelTruncation() *Builder {
	b.withoutTrunc = true

	return b
}

// BlockPreviews shows each block's values as a View page would, and its
// form only once the user edits it.
func (b *Builder) BlockPreviews() *Builder {
	b.blockPreviews = true

	return b
}

func (b *Builder) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(b.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	element, isList := listItem(column.Type)
	var typeField, dataField reflect.StructField
	switch {
	case !isList || element.Kind() != reflect.Struct:
		problems = append(problems, fmt.Errorf("the %s builder writes a list of blocks, which its column, of type %s, can't hold: use a db.JSON of a list of structs with a type and a data field", column.Column, column.Type))
	case len(b.blocks) == 0:
		problems = append(problems, fmt.Errorf("the %s builder has no type of block: add one with Block", column.Column))
	default:
		var hasType, hasData bool
		typeField, hasType = jsonField(element, "type")
		dataField, hasData = jsonField(element, "data")
		if !hasType || typeField.Type.Kind() != reflect.String || !hasData {
			problems = append(problems, fmt.Errorf("the %s builder's blocks are %s, which needs a string field tagged json:\"type\" and a field tagged json:\"data\"", column.Column, element))
		}
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	var blocks []schema.BuilderBlock
	var kinds []bind.ItemKind
	var forms []boundItems
	var declared []*BuilderBlock
	for _, block := range b.blocks {
		what := "the " + column.Column + " builder's " + block.name + " blocks"
		if slices.ContainsFunc(kinds, func(kind bind.ItemKind) bool { return kind.Block == block.name }) {
			problems = append(problems, fmt.Errorf("the %s builder has two types of block named %s", column.Column, block.name))
			continue
		}
		if !canHold(dataField.Type, block.items.item) {
			problems = append(problems, fmt.Errorf("%s hold the type %s, which the data field of %s, of type %s, can't", what, block.items.item, element, dataField.Type))
			continue
		}
		items, err := block.items.bind(what)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		label := i18n.LabelOf(cmp.Or(block.label, bind.Field{Column: block.name}.Label()))
		if block.labelKey != nil {
			label = *block.labelKey
		}
		schemaBlock := schema.BuilderBlock{Name: block.name, Label: label.Message(context.Background()), Icon: block.icon, Group: optional.Of(block.group), Columns: block.items.columns, Children: items.components}
		if block.maxItems > 0 {
			schemaBlock.MaxItems = new(block.maxItems)
		}
		blocks, forms, declared = append(blocks, schemaBlock), append(forms, items), append(declared, block)
		kinds = append(kinds, bind.ItemKind{Block: block.name, Label: label, MaxItems: block.maxItems, Inputs: items.inputs})
	}
	b.defaultUnlessSet(reflect.MakeSlice(reflect.SliceOf(element), 0, 0).Interface())
	resolved, err := b.resolve(probe, b.listRules()...)
	if err := errors.Join(append(problems, err)...); err != nil {
		return schema.Component{}, nil, err
	}
	b.blockProps = func(ctx context.Context) (map[string]any, error) {
		shown := slices.Clone(blocks)
		for index, block := range declared {
			children, err := forms[index].shown(ctx)
			if err != nil {
				return nil, err
			}
			shown[index].Label, shown[index].Children = kinds[index].Label.Message(ctx), children
			if block.groupKey != nil {
				shown[index].Group = new(block.groupKey.Message(ctx))
			}
		}
		return map[string]any{"blocks": shown}, nil
	}
	builder := &schema.Builder{
		FieldBase:          resolved.base,
		Blocks:             blocks,
		AddActionLabel:     optional.Of(b.addActionLabel),
		AddActionAlignment: b.addActionAlignment,
		BlockPickerColumns: b.blockPickerColumns,
		BlockPickerWidth:   b.blockPickerWidth,
	}
	b.flags(&listFlags{
		addBetween: &builder.AddBetween, withoutAdding: &builder.WithoutAdding, withoutDeleting: &builder.WithoutDeleting,
		withoutReordering: &builder.WithoutReordering, reorderableWithButtons: &builder.ReorderableWithButtons,
		requiresDeleteConfirmation: &builder.RequiresDeleteConfirmation, cloneable: &builder.Cloneable,
		collapsible: &builder.Collapsible, collapsed: &builder.Collapsed,
	})
	setFlags(map[**bool]bool{
		&builder.Searchable: b.searchable, &builder.BlockIcons: b.blockIcons, &builder.BlockPreviews: b.blockPreviews,
		&builder.WithoutBlockNumbers: b.withoutNumbers, &builder.WithoutBlockLabelTruncation: b.withoutTrunc,
	})
	for value, count := range map[**int]int{&builder.MinItems: b.minItems, &builder.MaxItems: b.maxItems} {
		if count > 0 {
			*value = new(count)
		}
	}
	input := resolved.input
	var all []bind.Input
	for _, kind := range kinds {
		all = append(all, kind.Inputs...)
	}
	input.Items = &bind.Items{Kinds: kinds, Blocks: true, MaxItemsForProcessing: b.processing}
	input.Wire = reflect.TypeFor[[]any]()
	input.Dehydrate = dehydrateItems(column.Type, element, func(bound bind.Item, into reflect.Value) error {
		into.FieldByIndex(typeField.Index).SetString(bound.Kind.Block)
		block := slices.IndexFunc(b.blocks, func(block *BuilderBlock) bool { return block.name == bound.Kind.Block })
		data := reflect.New(b.blocks[block].items.item).Elem()
		if err := writeItem(bound, data); err != nil {
			return err
		}
		return setData(into.FieldByIndex(dataField.Index), data)
	})
	input.EditableFor = itemsEditableFor(input.EditableFor, all)
	component, err := schema.ComponentOf(schema.BuiltinComponent{Builder: builder})

	return component, []bind.Input{input}, err
}

// jsonField returns the field of t, a struct, whose JSON name is name.
func jsonField(t reflect.Type, name string) (reflect.StructField, bool) {
	for _, field := range reflect.VisibleFields(t) {
		tag, _, _ := strings.Cut(field.Tag.Get("json"), ",")
		if field.IsExported() && !field.Anonymous && tag == name {
			return field, true
		}
	}

	return reflect.StructField{}, false
}

// canHold reports whether a data field of type data holds a block's data of
// type block: as it is, or as JSON.
func canHold(data, block reflect.Type) bool {
	return block.AssignableTo(data) || data == reflect.TypeFor[jsontext.Value]()
}

// setData sets field, a block's data field, to data.
func setData(field, data reflect.Value) error {
	if data.Type().AssignableTo(field.Type()) {
		field.Set(data)
		return nil
	}
	written, err := json.Marshal(data.Interface())
	if err != nil {
		return err
	}
	field.Set(reflect.ValueOf(jsontext.Value(written)))

	return nil
}

// BuilderBlock is a type of block of a [Builder]: the type its blocks
// carry, and the form that their data fills, over a struct B.
type BuilderBlock struct {
	name     string
	label    string
	labelKey *i18n.Label
	icon     schema.Icon
	group    string
	groupKey *i18n.Label
	maxItems int
	items    itemForm
}

// NewBuilderBlock returns the type of block whose blocks carry the type
// name, and whose data, a B, fills the form that build lays out, in one
// column unless Columns says otherwise. It is labelled by its name, as
// "Heading" for heading, unless Label says otherwise.
func NewBuilderBlock[B any](name string, build func(block *B) []Component) *BuilderBlock {
	return &BuilderBlock{name: name, items: newItemForm(build)}
}

// Label names the block label in the picker and on its blocks: words, or a
// catalog's label, which reads in the request's locale.
func (b *BuilderBlock) Label[T i18n.Words](label T) *BuilderBlock {
	b.label, b.labelKey = i18n.WordsOf(label)

	return b
}

// Icon shows icon beside the block's label in the picker, and with the
// builder's BlockIcons, on its blocks.
func (b *BuilderBlock) Icon(icon schema.Icon) *BuilderBlock {
	b.icon = icon

	return b
}

// Group offers the block under the heading group, words or a catalog's
// label, in the picker, after the blocks of no group, with the other blocks
// of that group.
func (b *BuilderBlock) Group[T i18n.Words](group T) *BuilderBlock {
	b.group, b.groupKey = i18n.WordsOf(group)

	return b
}

// MaxItems takes at most count blocks of this type: the picker stops
// offering it once the list holds count, and a save with more fails on the
// list.
func (b *BuilderBlock) MaxItems(count int) *BuilderBlock {
	b.maxItems = count

	return b
}

// Columns lays the block's form out in as many of columns as its container
// fits.
func (b *BuilderBlock) Columns(columns int) *BuilderBlock {
	b.items.columns = grid.Columns(columns)

	return b
}

// requestOwnProps returns the blocks as each request shows them, which the
// field's requestProps adds.
func (b *Builder) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	return b.blockProps
}
