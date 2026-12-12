package schema

// Repeater is a list of items that each fill the form of its children, laid out in its columns. The
// value is a JSON array of objects, each the values of an item's fields by name, and an item's errors
// are keyed by its path, such as `members.0.name`. The items show as cards, one under another or in
// its grid, as the rows of its table, or, simple, as their one field each.
type Repeater struct {
	FieldBase

	// AddActionAlignment is where the button that adds an item sits under the list: at its start
	// unless set.
	AddActionAlignment Alignment `json:"addActionAlignment,omitzero"`
	// AddActionLabel is the label of the button that adds an item. The renderer's default is the
	// catalog's.
	AddActionLabel *string `json:"addActionLabel,omitzero"`
	// AddBetween is whether a button between two items adds one there.
	AddBetween *bool `json:"addBetween,omitzero"`
	// Addable is whether the user may add items.
	Addable *bool `json:"addable,omitzero"`
	// Children is the fields and layouts of each item.
	Children []Component `json:"children"`
	// Cloneable is whether the user may add a copy of an item after it.
	Cloneable *bool `json:"cloneable,omitzero"`
	// Collapsed is whether collapsible items start collapsed.
	Collapsed *bool `json:"collapsed,omitzero"`
	// Collapsible is whether the user can collapse each item.
	Collapsible *bool `json:"collapsible,omitzero"`
	// Columns is the columns that each item lays its children out in.
	Columns Responsive[int] `json:"columns"`
	// Compact is whether the items take less room: tighter cards, or a table's tighter cells.
	Compact *bool `json:"compact,omitzero"`
	// DefaultItems is how many items a form without a value starts with, when more than MinItems.
	DefaultItems *int `json:"defaultItems,omitzero"`
	// Deletable is whether the user may delete items.
	Deletable *bool `json:"deletable,omitzero"`
	// ExtraItemActions is the actions on each item beside its own buttons, which the browser runs on
	// the item's values.
	ExtraItemActions []FormAction `json:"extraItemActions,omitzero"`
	// Grid is the columns that the cards of the items are laid out in, one under another when unset.
	Grid *Responsive[int] `json:"grid,omitzero"`
	// ItemLabel is the field of each item whose value labels the item.
	ItemLabel *string `json:"itemLabel,omitzero"`
	// ItemNumbers is whether each item's heading starts with its position in the list.
	ItemNumbers *bool `json:"itemNumbers,omitzero"`
	// MaxItems is the most items the list takes, past which it can't add one.
	MaxItems *int `json:"maxItems,omitzero"`
	// MinItems is the fewest items the list takes, which a form without a value starts with.
	MinItems *int `json:"minItems,omitzero"`
	// Reorderable is whether the user may move items, by dragging them or with the keyboard.
	Reorderable *bool `json:"reorderable,omitzero"`
	// ReorderableWithButtons is whether each item also has buttons that move it up and down.
	ReorderableWithButtons *bool `json:"reorderableWithButtons,omitzero"`
	// RequiresDeleteConfirmation is whether deleting an item asks the user to confirm first.
	RequiresDeleteConfirmation *bool `json:"requiresDeleteConfirmation,omitzero"`
	// Simple is whether each item shows its one field alone, without a card or a heading.
	Simple *bool `json:"simple,omitzero"`
	// Table is the columns of the table whose rows are the items, each heading the cell of the
	// component of Children in the same place. Empty for cards.
	Table []RepeaterColumn `json:"table,omitzero"`
	// TruncateItemLabel is whether a long heading of an item is cut to one line, as it is unless the
	// repeater says not.
	TruncateItemLabel *bool `json:"truncateItemLabel,omitzero"`
}

// RepeaterColumn is a column of a [Repeater]'s table, which heads the cells of one of its components.
type RepeaterColumn struct {
	// Alignment is how the header and its cells align.
	Alignment Alignment `json:"alignment,omitzero"`
	// HiddenHeaderLabel is whether the header is hidden from sight.
	HiddenHeaderLabel *bool `json:"hiddenHeaderLabel,omitzero"`
	// Label is the header, which screen readers read out even when it is hidden.
	Label string `json:"label"`
	// Required is whether the header carries the required mark.
	Required *bool `json:"required,omitzero"`
	// Width is the column's width, as a CSS length.
	Width *string `json:"width,omitzero"`
	// WrapHeader is whether a long header wraps onto more lines.
	WrapHeader *bool `json:"wrapHeader,omitzero"`
}

// Builder is a list of blocks, each of one of its blocks' types and filling that block's form. The
// value is a JSON array of `{ "type": .., "data": .. }` objects, data holding the values of the
// block's fields by name, and a block's errors are keyed by its path, such as
// `content.0.data.title`.
type Builder struct {
	FieldBase

	// AddActionAlignment is where the button that adds a block sits under the list: at its start
	// unless set.
	AddActionAlignment Alignment `json:"addActionAlignment,omitzero"`
	// AddActionLabel is the label of the button that adds a block. The renderer's default is the
	// catalog's.
	AddActionLabel *string `json:"addActionLabel,omitzero"`
	// AddBetween is whether a button between two blocks adds one there.
	AddBetween *bool `json:"addBetween,omitzero"`
	// Addable is whether the user may add blocks.
	Addable *bool `json:"addable,omitzero"`
	// BlockIcons is whether each block's heading carries its type's icon, which the picker shows
	// anyway.
	BlockIcons *bool `json:"blockIcons,omitzero"`
	// BlockNumbers is whether each block's heading carries its position in the list.
	BlockNumbers *bool `json:"blockNumbers,omitzero"`
	// BlockPickerColumns is the columns that the picker of the types of block lays them out in, one
	// when unset.
	BlockPickerColumns *Responsive[int] `json:"blockPickerColumns,omitzero"`
	// BlockPickerWidth is how wide the picker of the types of block is at most.
	BlockPickerWidth Width `json:"blockPickerWidth,omitzero"`
	// BlockPreviews is whether each block shows its values as a View page would, and its form only
	// once the user edits it.
	BlockPreviews *bool `json:"blockPreviews,omitzero"`
	// Blocks is the types of block that the list takes, in the order the renderer offers them.
	Blocks []BuilderBlock `json:"blocks"`
	// Cloneable is whether the user may add a copy of a block after it.
	Cloneable *bool `json:"cloneable,omitzero"`
	// Collapsed is whether collapsible blocks start collapsed.
	Collapsed *bool `json:"collapsed,omitzero"`
	// Collapsible is whether the user can collapse each block.
	Collapsible *bool `json:"collapsible,omitzero"`
	// Deletable is whether the user may delete blocks.
	Deletable *bool `json:"deletable,omitzero"`
	// MaxItems is the most blocks the list takes, past which it can't add one.
	MaxItems *int `json:"maxItems,omitzero"`
	// MinItems is the fewest blocks the list takes.
	MinItems *int `json:"minItems,omitzero"`
	// Reorderable is whether the user may move blocks, by dragging them or with the keyboard.
	Reorderable *bool `json:"reorderable,omitzero"`
	// ReorderableWithButtons is whether each block also has buttons that move it up and down.
	ReorderableWithButtons *bool `json:"reorderableWithButtons,omitzero"`
	// RequiresDeleteConfirmation is whether deleting a block asks the user to confirm first.
	RequiresDeleteConfirmation *bool `json:"requiresDeleteConfirmation,omitzero"`
	// Searchable is whether the picker filters the types of block by label as the user types.
	Searchable *bool `json:"searchable,omitzero"`
	// TruncateBlockLabel is whether a long heading of a block is cut to one line, as it is unless the
	// builder says not.
	TruncateBlockLabel *bool `json:"truncateBlockLabel,omitzero"`
}

// BuilderBlock is a type of block of a [Builder]: the type its blocks carry, and the form of its
// children that their data fills, laid out in its columns.
type BuilderBlock struct {
	// Children is the fields and layouts of each block of this type.
	Children []Component `json:"children"`
	// Columns is the columns that each block lays its children out in.
	Columns Responsive[int] `json:"columns"`
	// Group is the heading of the picker's group that offers the block, none for the blocks that the
	// picker offers first, under no heading.
	Group *string `json:"group,omitzero"`
	// Icon is the icon beside the block's name in the picker, and with BlockIcons, on its items.
	Icon Icon `json:"icon,omitzero"`
	// Label is the block's name in the menu that adds one, and on its items.
	Label string `json:"label"`
	// MaxItems is the most blocks of this type the list takes, past which the picker no longer offers
	// it.
	MaxItems *int `json:"maxItems,omitzero"`
	// Name is the block's type, which each item stores beside its data.
	Name string `json:"name"`
}
