package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"slices"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Access is what one user may do with a form's fields, by their VisibleFor
// and EditableFor: the columns of the fields hidden from them, which the
// pages leave out with their values, and of those that they see read-only,
// and the same of the fields of each list's items. The server neither
// validates nor writes either.
type Access struct {
	hidden   map[string]bool
	readOnly map[string]bool
	// leftOut are the columns that only a write of the others locks, whose values the conditions still read.
	leftOut map[string]bool
	// A JSON list is written whole, so one with an item's field that the user may not see or change is read-only.
	items map[string]Access
	// confirmed are the columns hidden because they ask for a password that the panel doesn't take of the user.
	confirmed map[string]bool
}

type confirmationKey struct{}

// WithoutPassword returns ctx for a user whose password the panel doesn't
// take: a form leaves out the field that asks for it, and confirm refuses
// the save that required it until the user confirms that it's them. Without
// a confirm, the panel takes the password.
func WithoutPassword(ctx context.Context, confirm func(context.Context) error) context.Context {
	return context.WithValue(ctx, confirmationKey{}, confirm)
}

// Confirm is the confirm of [WithoutPassword].
func Confirm(ctx context.Context) error {
	if confirm := confirmOf(ctx); confirm != nil {
		return confirm(ctx)
	}

	return nil
}

func confirmOf(ctx context.Context) func(context.Context) error {
	confirm, _ := ctx.Value(confirmationKey{}).(func(context.Context) error)

	return confirm
}

// ResolveAccess asks the abilities of inputs, and of their lists' items'
// fields, about the user on ctx, and leaves out the fields that ask for a
// password that they don't have.
func ResolveAccess(ctx context.Context, inputs []Input) (Access, error) {
	access, err := fieldAccess(ctx, inputs)
	if err != nil || confirmOf(ctx) == nil {
		return access, err
	}
	for _, input := range inputs {
		if column := input.Field.Column; input.CurrentPassword && !access.hidden[column] {
			if access.confirmed == nil {
				access.confirmed = map[string]bool{}
			}
			access.hidden[column], access.confirmed[column] = true, true
		}
	}

	return access, nil
}

func fieldAccess(ctx context.Context, inputs []Input) (Access, error) {
	access := Access{hidden: map[string]bool{}, readOnly: map[string]bool{}}
	for _, input := range inputs {
		column := input.Field.Column
		if input.VisibleFor != nil {
			visible, err := input.VisibleFor.Allows(ctx)
			if err != nil {
				return Access{}, err
			}
			if !visible {
				access.hidden[column] = true
				continue
			}
		}
		if input.EditableFor != nil {
			editable, err := input.EditableFor.Allows(ctx)
			if err != nil {
				return Access{}, err
			}
			if !editable {
				access.readOnly[column] = true
			}
		}
		if input.Items == nil {
			continue
		}
		for _, kind := range input.Items.Kinds {
			items, err := fieldAccess(ctx, kind.Inputs)
			if err != nil {
				return Access{}, err
			}
			// A layout shows its record's fields read-only one by one.
			if input.Items.One && access.readOnly[column] {
				items = items.LockAll(kind.Inputs)
			}
			if !items.isRestricted() {
				continue
			}
			if access.items == nil {
				access.items = map[string]Access{}
			}
			access.items[itemsKey(column, kind.Block)] = items
		}
	}

	return access, nil
}

// ResolveEntryAccess asks the abilities of entries about the user on ctx, for
// an Access that hides each name that entries declare and show none of. An
// ability that denies one entry leaves out every entry of its name, as the
// pages do. The items of a list that several entries repeat hide a name that
// one of them denies and no other shows.
func ResolveEntryAccess(ctx context.Context, entries []Entry) (Access, error) {
	return entryAccess(ctx, [][]Entry{entries})
}

func entryAccess(ctx context.Context, lists [][]Entry) (Access, error) {
	hidden, shown := map[string]bool{}, map[string]bool{}
	repeated := map[string][][]Entry{}
	for _, entries := range lists {
		denied := map[string]bool{}
		for _, entry := range entries {
			if entry.VisibleFor == nil {
				continue
			}
			visible, err := entry.VisibleFor.Allows(ctx)
			if err != nil {
				return Access{}, err
			}
			if !visible {
				denied[entry.Name], hidden[entry.Name] = true, true
			}
		}
		for _, entry := range entries {
			if denied[entry.Name] {
				continue
			}
			shown[entry.Name] = true
			if len(entry.Items) > 0 {
				repeated[entry.Name] = append(repeated[entry.Name], entry.Items)
			}
		}
	}
	maps.DeleteFunc(hidden, func(name string, _ bool) bool { return shown[name] })
	access := Access{hidden: hidden, items: map[string]Access{}}
	for name, lists := range repeated {
		items, err := entryAccess(ctx, lists)
		if err != nil {
			return Access{}, err
		}
		if items.isRestricted() {
			access.items[name] = items
		}
	}

	return access, nil
}

// HidingNames returns the access that hides names.
func HidingNames(names []string) Access {
	access := Access{hidden: map[string]bool{}}
	for _, name := range names {
		access.hidden[name] = true
	}

	return access
}

// Hiding returns the access that also hides what other hides, of each list's
// items too.
func (a Access) Hiding(other Access) Access {
	hidden := map[string]bool{}
	maps.Copy(hidden, a.hidden)
	maps.Copy(hidden, other.hidden)
	items := map[string]Access{}
	maps.Copy(items, a.items)
	for key, access := range other.items {
		items[key] = items[key].Hiding(access)
	}
	a.hidden, a.items = hidden, items

	return a
}

// MarshalJSONTo writes the fields that the access hides and locks, which the
// key of a schema that it shapes holds.
func (a Access) MarshalJSONTo(enc *jsontext.Encoder) error {
	return json.MarshalEncode(enc, struct {
		Hidden   map[string]bool   `json:"hidden,omitempty"`
		ReadOnly map[string]bool   `json:"readOnly,omitempty"`
		Items    map[string]Access `json:"items,omitempty"`
	}{a.hidden, a.readOnly, a.items}, json.Deterministic(true))
}

func itemsKey(column, block string) string {
	if block == "" {
		return column
	}

	return column + "." + block
}

// Items is the access to the fields of the items of the list column, or of
// its blocks of the type block.
func (a Access) Items(column, block string) Access {
	return a.items[itemsKey(column, block)]
}

// HidesAny reports whether the access hides a field, of the items of a list
// too.
func (a Access) HidesAny() bool {
	return len(a.hidden) > 0 || slices.ContainsFunc(slices.Collect(maps.Values(a.items)), Access.HidesAny)
}

func (a Access) isRestricted() bool {
	return len(a.hidden) > 0 || len(a.readOnly) > 0 || len(a.items) > 0
}

// IsHidden reports whether the pages leave out the field of column.
func (a Access) IsHidden(column string) bool {
	return a.hidden[column]
}

// Confirmed returns the access that shows the fields that a confirmation
// stands for, and their columns, without those that the user may not write.
func (a Access) Confirmed() (Access, []string) {
	columns := slices.DeleteFunc(slices.Collect(maps.Keys(a.confirmed)), func(column string) bool { return a.readOnly[column] })
	shown := maps.Clone(a.hidden)
	for _, column := range columns {
		delete(shown, column)
	}
	a.hidden = shown

	return a, columns
}

// IsLocked reports whether the user may not write the field of column: it
// is hidden from them, or read-only.
func (a Access) IsLocked(column string) bool {
	return a.hidden[column] || a.readOnly[column]
}

// At is what the user may do with the field at path, such as cover, a
// repeater item's speakers.headshot or a builder block's
// sections.sponsor.logo: hidden when it or a list around it is hidden from
// them, and locked when they may not write one of those.
func (a Access) At(path string) (hidden, locked bool) {
	column, rest, nested := strings.Cut(path, ".")
	hidden, locked = a.IsHidden(column), a.IsLocked(column)
	if !nested {
		return hidden, locked
	}
	items, ok := a.items[column]
	if !ok {
		var block string
		block, rest, _ = strings.Cut(rest, ".")
		items = a.items[itemsKey(column, block)]
	}
	itemHidden, itemLocked := items.At(rest)

	return hidden || itemHidden, locked || itemLocked
}

// Without returns the access with the field of column hidden too, such as a
// layout over a related record that the user may not view.
func (a Access) Without(column string) Access {
	hidden := maps.Clone(a.hidden)
	if hidden == nil {
		hidden = map[string]bool{}
	}
	hidden[column] = true
	a.hidden = hidden

	return a
}

// Hide removes the values of the hidden fields from record, such as the
// record of an edit page, and those of the hidden fields of each list's
// items, and of a related record's layout, from theirs.
func (a Access) Hide(record schema.ResourceRecord) {
	for column := range a.hidden {
		delete(record, column)
	}
	a.HideItems(record)
}

// HideEntries removes from states, what a form's entries show of its record,
// the values and the URLs of the names that the access hides.
func (a Access) HideEntries(states schema.EntryStates) {
	a.Hide(states.Values)
	for column := range a.hidden {
		delete(states.URLs, column)
	}
	var given map[string]jsontext.Value
	if json.Unmarshal(states.Values[schema.EntryStatesKey], &given) != nil {
		return
	}
	maps.DeleteFunc(given, func(entry string, _ jsontext.Value) bool { return a.hidden[entry] })
	if encoded, err := json.Marshal(given, json.Deterministic(true)); err == nil {
		states.Values[schema.EntryStatesKey] = encoded
	}
}

// HideItems removes the values of the hidden fields of each list's items
// from record, and leaves its own.
func (a Access) HideItems(record schema.ResourceRecord) {
	for key, items := range a.items {
		column, block, _ := strings.Cut(key, ".")
		if record[column].Kind() == '{' {
			var related schema.ResourceRecord
			if json.Unmarshal(record[column], &related) == nil {
				items.Hide(related)
				if encoded, err := json.Marshal(related, json.Deterministic(true)); err == nil {
					record[column] = encoded
				}
			}
			continue
		}
		var list []map[string]jsontext.Value
		if json.Unmarshal(record[column], &list) != nil {
			continue
		}
		for _, item := range list {
			if block == "" {
				items.Hide(item)
				continue
			}
			var kind string
			var data schema.ResourceRecord
			if json.Unmarshal(item["type"], &kind) != nil || kind != block || json.Unmarshal(item["data"], &data) != nil {
				continue
			}
			items.Hide(data)
			if encoded, err := json.Marshal(data, json.Deterministic(true)); err == nil {
				item["data"] = encoded
			}
		}
		if encoded, err := json.Marshal(list, json.Deterministic(true)); err == nil {
			record[column] = encoded
		}
	}
}

// Form returns form as the user sees it: without the hidden fields, with
// the read-only ones marked so, and each list's items' fields, and those of a
// related record's layout, likewise.
func (a Access) Form(form schema.Form) schema.Form {
	if !a.isRestricted() {
		return form
	}
	form.Components = eachField(form.Components, func(column string, component *schema.Component) bool {
		if a.hidden[column] {
			return false
		}
		if a.readOnly[column] {
			dropModals(component)
			if !EditsRelated(*component) {
				setProp(component, "readOnly", jsontext.Value("true"))
			}
		}
		a.itemsForm(column, component)
		return true
	})

	return form
}

// dropModals removes from component, a read-only field, the modals of its select and of those of its items.
func dropModals(component *schema.Component) {
	component.Props = maps.Clone(component.Props)
	for _, name := range []string{"createOptionForm", "editOptionForm", "tableSelect", "typeModals"} {
		delete(component.Props, name)
	}
	dropped := func(encoded jsontext.Value) (jsontext.Value, bool) {
		var children []schema.Component
		if json.Unmarshal(encoded, &children) != nil {
			return nil, false
		}
		for i := range children {
			dropModals(&children[i])
		}
		kept, err := json.Marshal(children)
		return kept, err == nil
	}
	if kept, ok := dropped(component.Props["children"]); ok {
		component.Props["children"] = kept
	}
	var blocks []map[string]jsontext.Value
	if json.Unmarshal(component.Props["blocks"], &blocks) != nil {
		return
	}
	for _, block := range blocks {
		if kept, ok := dropped(block["children"]); ok {
			block["children"] = kept
		}
	}
	if encoded, err := json.Marshal(blocks, json.Deterministic(true)); err == nil {
		component.Props["blocks"] = encoded
	}
}

func (a Access) itemsForm(column string, component *schema.Component) {
	if len(a.items) == 0 {
		return
	}
	changeItems(component, func(block string) func(schema.Form) schema.Form {
		if items, ok := a.items[itemsKey(column, block)]; ok {
			return items.Form
		}
		return nil
	})
}

// changeItems changes the form of component's items, and of those of each of its blocks, with what of returns for the
// block, "" for a repeater's or a layout's, or leaves it when that is nil.
func changeItems(component *schema.Component, of func(block string) func(schema.Form) schema.Form) {
	changed := func(encoded jsontext.Value, block string) (jsontext.Value, bool) {
		change := of(block)
		var children []schema.Component
		if change == nil || json.Unmarshal(encoded, &children) != nil {
			return nil, false
		}
		kept, err := json.Marshal(change(schema.Form{Components: children}).Components)
		return kept, err == nil
	}
	if kept, ok := changed(component.Props["children"], ""); ok {
		setProp(component, "children", kept)
	}
	var blocks []map[string]jsontext.Value
	if json.Unmarshal(component.Props["blocks"], &blocks) != nil {
		return
	}
	isChanged := false
	for _, block := range blocks {
		var name string
		_ = json.Unmarshal(block["name"], &name)
		if kept, ok := changed(block["children"], name); ok {
			block["children"], isChanged = kept, true
		}
	}
	if encoded, err := json.Marshal(blocks, json.Deterministic(true)); isChanged && err == nil {
		setProp(component, "blocks", encoded)
	}
}

func modalProps(grants map[string]SelectModals) map[string]any {
	props := map[string]any{}
	typed := map[string]schema.OptionModals{}
	for kind, grant := range grants {
		if kind != "" {
			typed[kind] = schema.OptionModals{
				CreateOptionForm: shown(grant.CreateOptionForm),
				EditOptionForm:   shown(grant.EditOptionForm),
				TableSelect:      shown(grant.TableSelect),
			}
			continue
		}
		for name, granted := range map[string]bool{
			"createOptionForm": grant.CreateOptionForm,
			"editOptionForm":   grant.EditOptionForm,
			"tableSelect":      grant.TableSelect,
		} {
			if granted {
				props[name] = true
			}
		}
	}
	if len(typed) > 0 {
		props["typeModals"] = typed
	}

	return props
}

// shown is a flag of the wire that is true or absent.
func shown(on bool) *bool {
	if !on {
		return nil
	}

	return new(true)
}

// ResolveDefaults returns the defaults of the inputs, and of their lists'
// items' fields, that compute theirs for the request on ctx: by column, or by
// path for an item's, such as speakers.topic or sections.story.post_id.
func ResolveDefaults(ctx context.Context, inputs []Input) (map[string]jsontext.Value, error) {
	var defaults map[string]jsontext.Value
	for path, input := range FieldsOf(inputs, "") {
		if input.DefaultFunc == nil {
			continue
		}
		value, err := input.DefaultFunc(ctx)
		if err != nil {
			return nil, err
		}
		if input.Choice {
			if value, err = OptionValue(value); err != nil {
				return nil, err
			}
		}
		if defaults == nil {
			defaults = map[string]jsontext.Value{}
		}
		defaults[path] = value
	}

	return defaults, nil
}

// OptionValue returns start, a choice's default, as its options hold it: a
// number, and each number of a list, becomes text.
func OptionValue(start jsontext.Value) (jsontext.Value, error) {
	switch start.Kind() {
	case '0':
		return jsontext.AppendQuote(nil, start)
	case '[':
		var items []jsontext.Value
		if err := json.Unmarshal(start, &items); err != nil {
			return nil, err
		}
		for i, item := range items {
			value, err := OptionValue(item)
			if err != nil {
				return nil, err
			}
			items[i] = value
		}
		return json.Marshal(items)
	}

	return start, nil
}

// ItemDefaults returns those of defaults, as [ResolveDefaults] returns them,
// that the items of the list column start with, or its blocks of the type
// block, by the column or the path that the item's form knows them by.
func ItemDefaults(defaults map[string]jsontext.Value, column, block string) map[string]jsontext.Value {
	var items map[string]jsontext.Value
	for path, value := range defaults {
		if inner, ok := strings.CutPrefix(path, itemsKey(column, block)+"."); ok {
			if items == nil {
				items = map[string]jsontext.Value{}
			}
			items[inner] = value
		}
	}

	return items
}

// Fill returns form with values, by column or by path as [ResolveDefaults]
// returns them, as the defaults of its fields, which the create page and an
// item that the user adds start with.
func Fill(form schema.Form, values map[string]jsontext.Value) schema.Form {
	if len(values) == 0 {
		return form
	}
	form.Components = eachField(form.Components, func(column string, component *schema.Component) bool {
		if value, ok := values[column]; ok {
			setProp(component, "default", value)
		}
		changeItems(component, func(block string) func(schema.Form) schema.Form {
			items := ItemDefaults(values, column, block)
			if len(items) == 0 {
				return nil
			}
			return func(form schema.Form) schema.Form { return Fill(form, items) }
		})
		return true
	})

	return form
}

// A field's own children, such as a repeater's, are named within it, so only a layout's are fields of the form.
func eachField(components []schema.Component, change func(column string, component *schema.Component) bool) []schema.Component {
	changed := make([]schema.Component, 0, len(components))
	for _, component := range components {
		if column := FieldOf(component); column != "" {
			if !change(column, &component) {
				continue
			}
		} else {
			var children []schema.Component
			if value, ok := component.Props["children"]; ok && json.Unmarshal(value, &children) == nil {
				if kept, err := json.Marshal(eachField(children, change)); err == nil {
					setProp(&component, "children", kept)
				}
			}
		}
		changed = append(changed, component)
	}

	return changed
}

func setProp(component *schema.Component, name string, value jsontext.Value) {
	component.Props = maps.Clone(component.Props)
	component.Props[name] = value
}

// FieldOf returns the name that component has among its form's fields and
// entries: its own, or that of the relationship whose record it edits, within
// which its children are named. It is "" for any other layout.
func FieldOf(component schema.Component) string {
	if name := nameOf(component); name != "" {
		return name
	}
	var relationship schema.LayoutRelationship
	if value, ok := component.Props["relationship"]; ok && json.Unmarshal(value, &relationship) == nil {
		return relationship.Name
	}

	return ""
}

// EditsRelated reports whether component is a layout over one related record,
// rather than a field, whose relationship holds the records that it offers.
func EditsRelated(component schema.Component) bool {
	return nameOf(component) == "" && FieldOf(component) != ""
}

func nameOf(component schema.Component) string {
	var name string
	if value, ok := component.Props["name"]; ok && json.Unmarshal(value, &name) == nil {
		return name
	}

	return ""
}
