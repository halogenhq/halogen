package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"math"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// DefinitionFormStatePatch is the contract's definition of what a live field's hook changed in
// its form.
const DefinitionFormStatePatch = "schema.schema.json#/$defs/FormStatePatch"

// FormPage is a page that holds a resource's form, as a test reads it: the create, edit or View
// page, or the list, which carries the create form and a simple resource's edit modal. Its
// assertions report a failure on the test with the page's component and URL, and return the page
// for chaining:
//
//	page := editor.Get("/admin/forge/posts/2/edit")
//	halogentest.ReadFormPage(t, page).
//		AssertFormFieldHidden("published_at").
//		AssertFormFieldReadOnly("fee")
type FormPage struct {
	t     testing.TB
	page  *page
	url   string
	props map[string]any
}

// ReadFormPage reads response, an Inertia page that a panel rendered, after checking its props,
// its flash and its errors against the contract, as the HTTP cases do. It stops the test when the
// response isn't a page or the contract refuses it.
func ReadFormPage(t testing.TB, response *webtest.Response) *FormPage {
	t.Helper()
	p, err := readPage(response)
	if err != nil {
		t.Fatalf("%v: the response is a %d", err, response.Status)
	}
	var at string
	isPartial := false
	if response.Request != nil {
		at = response.Request.URL.RequestURI()
		isPartial = response.Request.Header.Get("X-Inertia-Partial-Data") != "" || response.Request.Header.Get("X-Inertia-Partial-Except") != ""
	}
	if problems := checkPage(p, isPartial); len(problems) > 0 {
		t.Fatalf("the page %s at %s:\n%s", p.Component, at, strings.Join(problems, "\n"))
	}
	props := map[string]any{}
	for name, value := range p.Props {
		var decoded any
		if err := json.Unmarshal(value, &decoded); err != nil {
			t.Fatalf("the prop %s of the page %s isn't JSON: %v", name, p.Component, err)
		}
		props[name] = decoded
	}

	return &FormPage{t: t, page: p, url: at, props: props}
}

// Field returns the form's field name, inside a layout or not, with its props, such as
// field["maxLength"]. It stops the test when the form has no such field. A field of a list's items
// is named by its path, as speakers.headshot in a repeater's and sections.sponsor.logo in a
// builder's blocks, here and in the assertions.
func (p *FormPage) Field(name string) map[string]any {
	p.t.Helper()
	field := findField(p.components(), name)
	if field == nil {
		var names []string
		fieldPaths(p.components(), "", &names)
		p.fatal("want the form to have the field %s, but it has %v", name, names)
	}

	return field
}

// Submitted returns what the page's form submits as the page starts it: the values of the fields
// that the page shows and writes, the record's or the fields' defaults, a list's items among them,
// once their expressions settle, as the browser resolves them.
func (p *FormPage) Submitted() map[string]any {
	p.t.Helper()

	return maps.Clone(p.state().submitted)
}

// AssertFormFieldExists fails the test unless the form has the field name, inside a layout or not.
func (p *FormPage) AssertFormFieldExists(name string) *FormPage {
	p.t.Helper()
	p.Field(name)

	return p
}

// AssertFormFieldDoesNotExist fails the test when the form has the field name, such as one that
// VisibleFor leaves out for the user.
func (p *FormPage) AssertFormFieldDoesNotExist(name string) *FormPage {
	p.t.Helper()
	if findField(p.components(), name) != nil {
		p.fail("want the form not to have the field %s, but it has", name)
	}

	return p
}

// AssertFormFieldHidden fails the test unless the page hides its form's field name: HiddenOn
// hides it, or a layout around it, on the page's operation, or its VisibleWhen or HiddenWhen does
// over the values that the page starts the form with, the record's or the fields' defaults. A field
// of a list's items is hidden with the list, or when each item that has it hides it over its own
// values; a list without one answers for the item that the user would add. The field must be in the
// form; one that VisibleFor leaves out isn't (see [FormPage.AssertFormFieldDoesNotExist]).
func (p *FormPage) AssertFormFieldHidden(name string) *FormPage {
	p.t.Helper()
	p.Field(name)
	if state := p.state(); !state.isHidden(name) {
		p.fail("want the form to hide the field %s on the %s page, but it shows it", name, state.operation)
	}

	return p
}

// AssertFormFieldVisible fails the test unless the page shows its form's field name, as
// [FormPage.AssertFormFieldHidden] asserts the opposite.
func (p *FormPage) AssertFormFieldVisible(name string) *FormPage {
	p.t.Helper()
	p.Field(name)
	if state := p.state(); state.isHidden(name) {
		p.fail("want the form to show the field %s on the %s page, but it hides it", name, state.operation)
	}

	return p
}

// AssertFormFieldDisabled fails the test unless the page shows its form's field name disabled:
// Disabled or DisabledOn disables it, or its DisabledWhen does over the values that the page
// starts the form with. A field of a list's items is disabled with the list, or when each item that
// has it disables it.
func (p *FormPage) AssertFormFieldDisabled(name string) *FormPage {
	p.t.Helper()
	p.Field(name)
	if state := p.state(); !state.isDisabled(name) {
		p.fail("want the form to disable the field %s on the %s page, but it doesn't", name, state.operation)
	}

	return p
}

// AssertFormFieldEnabled fails the test when the page disables its form's field name, as
// [FormPage.AssertFormFieldDisabled] asserts the opposite.
func (p *FormPage) AssertFormFieldEnabled(name string) *FormPage {
	p.t.Helper()
	p.Field(name)
	if state := p.state(); state.isDisabled(name) {
		p.fail("want the form to enable the field %s on the %s page, but it disables it", name, state.operation)
	}

	return p
}

// AssertFormFieldReadOnly fails the test unless the page shows its form's field name read-only,
// as ReadOnly does, or EditableFor for a user whom the policy doesn't let change it, or the form's
// DisabledWhen over the record.
func (p *FormPage) AssertFormFieldReadOnly(name string) *FormPage {
	p.t.Helper()
	if p.Field(name)["readOnly"] != true {
		p.fail("want the form's field %s to be read-only, but it isn't", name)
	}

	return p
}

// AssertHasNoFormErrors fails the test when the page shows a validation error.
func (p *FormPage) AssertHasNoFormErrors() *FormPage {
	p.t.Helper()
	if errors := p.formErrors(); len(errors) > 0 {
		p.fail("want the form to have no errors, but it has errors on %v", errors)
	}

	return p
}

// AssertHasFormErrors fails the test unless the page shows a validation error on each of the
// form's fields of columns, as it does after a save that [Resource.SubmittedFrom] sent from it.
func (p *FormPage) AssertHasFormErrors(columns ...string) *FormPage {
	p.t.Helper()
	errors := p.formErrors()
	for _, column := range columns {
		if !slices.Contains(errors, column) {
			p.fail("want the form to have an error on %s, but it has errors on %v", column, errors)
		}
	}

	return p
}

// components returns the form's components, as the page's resource carries them.
func (p *FormPage) components() []any {
	p.t.Helper()
	components, ok := dig(p.props, "resource", "form", "components").([]any)
	if !ok {
		p.fatal("want a page with a resource's form, but it has no resource.form.components")
	}

	return components
}

// formErrors returns the fields that the page's errors prop has an error on, in order.
func (p *FormPage) formErrors() []string {
	errors, _ := p.props["errors"].(map[string]any)

	return slices.Sorted(maps.Keys(errors))
}

// state returns the form as the page starts it.
func (p *FormPage) state() *formState {
	p.t.Helper()
	var operation schema.Operation
	_, modal := dig(p.props, "recordModal", "record").(map[string]any)
	switch component := p.page.Component; {
	case component == "Halogen/Resources/Edit", component == "Halogen/Resources/Index" && modal:
		operation = schema.OperationEdit
	case component == "Halogen/Resources/View":
		operation = schema.OperationView
	case component == "Halogen/Resources/Create", component == "Halogen/Resources/Index":
		operation = schema.OperationCreate
	default:
		p.fatal("want a page of a resource's record or list, but it's %s", component)
	}
	record, ok := p.props["record"].(map[string]any)
	if !ok {
		record, _ = dig(p.props, "recordModal", "record").(map[string]any)
	}
	state, err := newFormState(p.components(), operation, record)
	if err != nil {
		p.fatal("%v", err)
	}

	return state
}

func (p *FormPage) fail(format string, args ...any) {
	p.t.Helper()
	p.t.Errorf("the page %s at %s: %s", p.page.Component, p.url, fmt.Sprintf(format, args...))
}

func (p *FormPage) fatal(format string, args ...any) {
	p.t.Helper()
	p.t.Fatalf("the page %s at %s: %s", p.page.Component, p.url, fmt.Sprintf(format, args...))
}

// formComponent is a component of a form, with the expressions that hide and disable it.
type formComponent struct {
	props                                 map[string]any
	name, kind                            string
	visibleWhen, hiddenWhen, disabledWhen *schema.Expr
	// children are a layout's components, or those of each of a repeater's items.
	children []*formComponent
	// blocks are the components of a builder's blocks, by their names.
	blocks map[string][]*formComponent
}

// nested returns the components inside a layout or an entry. A repeater's children are its items'
// own.
func (c *formComponent) nested() []*formComponent {
	if c.kind == "Repeater" {
		return nil
	}

	return c.children
}

// formComponents reads components, a form's or a layout's children.
func formComponents(components []any) ([]*formComponent, error) {
	var read []*formComponent
	for _, item := range components {
		props, ok := item.(map[string]any)
		if !ok {
			return nil, fmt.Errorf("the form holds %v, which isn't a component", item)
		}
		component := &formComponent{props: props, blocks: map[string][]*formComponent{}}
		component.name, _ = props["name"].(string)
		component.kind, _ = props["component"].(string)
		for prop, expr := range map[string]**schema.Expr{"visibleWhen": &component.visibleWhen, "hiddenWhen": &component.hiddenWhen, "disabledWhen": &component.disabledWhen} {
			value, ok := props[prop]
			if !ok {
				continue
			}
			encoded, err := json.Marshal(value)
			if err != nil {
				return nil, err
			}
			if err := json.Unmarshal(encoded, expr); err != nil {
				return nil, fmt.Errorf("the %s of %s isn't an expression: %w", prop, component.name, err)
			}
		}
		children, _ := props["children"].([]any)
		var err error
		if component.children, err = formComponents(children); err != nil {
			return nil, err
		}
		blocks, _ := props["blocks"].([]any)
		for _, item := range blocks {
			block, _ := item.(map[string]any)
			name, _ := block["name"].(string)
			children, _ := block["children"].([]any)
			if component.blocks[name], err = formComponents(children); err != nil {
				return nil, err
			}
		}
		read = append(read, component)
	}

	return read, nil
}

// expressions reports whether the component's expressions hide it, and whether they disable it,
// over values.
func (c *formComponent) expressions(values map[string]any) (hidden, disabled bool) {
	hidden = c.visibleWhen != nil && !c.visibleWhen.Evaluate(values) || c.hiddenWhen != nil && c.hiddenWhen.Evaluate(values)
	disabled = c.disabledWhen != nil && c.disabledWhen.Evaluate(values)

	return hidden, disabled
}

// isDisabledOn reports whether Disabled or DisabledOn disables the component on operation's page.
func (c *formComponent) isDisabledOn(operation schema.Operation) bool {
	return c.props["disabled"] == true || includes(c.props["disabledOn"], operation)
}

// includes reports whether operations, a hiddenOn or disabledOn prop, includes operation.
func includes(operations any, operation schema.Operation) bool {
	list, _ := operations.([]any)

	return slices.Contains(list, any(string(operation)))
}

// shownComponents adds the components that operation's page shows to shown, inside the layouts
// that it shows or not, or those that every page shows when operation is empty.
func shownComponents(components []*formComponent, operation schema.Operation, shown *[]*formComponent) {
	for _, component := range components {
		if includes(component.props["hiddenOn"], operation) {
			continue
		}
		*shown = append(*shown, component)
		shownComponents(component.nested(), operation, shown)
	}
}

// shownFields returns the fields among the [shownComponents]: those with a name, other than layouts
// and entries, which submit nothing.
func shownFields(components []*formComponent, operation schema.Operation) []*formComponent {
	var shown []*formComponent
	shownComponents(components, operation, &shown)

	return slices.DeleteFunc(shown, func(component *formComponent) bool {
		_, children := component.props["children"]
		return component.name == "" || children && component.kind != "Repeater" || strings.HasSuffix(component.kind, "Entry")
	})
}

// formState is a form as its page starts it: the components that it shows on the page's
// operation, and the values that its fields submit once their expressions settle, as the browser
// resolves them (packages/core/src/expr.ts).
type formState struct {
	operation  schema.Operation
	components []*formComponent
	// values are what the form starts with, whether it submits them or not.
	values map[string]any
	// fields are the fields that the page shows, inside layouts or not, whose values the form
	// submits.
	fields []*formComponent
	// disabled are the shown fields that Disabled or DisabledOn disable on the page.
	disabled map[string]bool
	// submitted is what the form submits once the fields' expressions settle.
	submitted map[string]any
	// unsettled are the fields whose expressions never settle, which the browser disables.
	unsettled map[string]bool
}

// newFormState returns the form of components as operation's page starts it, with record's
// values, or the fields' defaults without a record.
func newFormState(components []any, operation schema.Operation, record map[string]any) (*formState, error) {
	read, err := formComponents(components)
	if err != nil {
		return nil, err
	}

	return startForm(read, operation, record), nil
}

// startForm returns the form of components, a page's or a list's item's, as [newFormState] does.
func startForm(components []*formComponent, operation schema.Operation, record map[string]any) *formState {
	fields := shownFields(components, operation)
	state := &formState{operation: operation, components: components, values: initialValues(fields, record), fields: fields, disabled: map[string]bool{}}
	for _, field := range fields {
		if field.isDisabledOn(operation) {
			state.disabled[field.name] = true
		}
	}
	state.settle()

	return state
}

// settle evaluates the fields' expressions until no field's state changes: a hidden or disabled
// field submits nothing, nor does a read-only one, which can change the others' expressions.
// When a round per field, and one more, leave some field's state still changing, those fields
// are unsettled.
func (f *formState) settle() {
	readOnly := map[string]bool{}
	for _, field := range f.fields {
		if field.props["readOnly"] == true {
			readOnly[field.name] = true
		}
	}
	excluded, changed := map[string]bool{}, map[string]bool{}
	for range len(f.fields) + 1 {
		f.submitted = map[string]any{}
		for name, value := range f.values {
			if !f.disabled[name] && !readOnly[name] && !excluded[name] {
				f.submitted[name] = value
			}
		}
		next := map[string]bool{}
		for _, field := range f.fields {
			if hidden, disabled := field.expressions(f.submitted); hidden || disabled {
				next[field.name] = true
			}
		}
		if maps.Equal(next, excluded) {
			f.unsettled = map[string]bool{}
			return
		}
		changed = map[string]bool{}
		for name := range next {
			if !excluded[name] {
				changed[name] = true
			}
		}
		for name := range excluded {
			if !next[name] {
				changed[name] = true
			}
		}
		excluded = next
	}
	f.unsettled = changed
}

// isHidden reports whether the page hides the component at path.
func (f *formState) isHidden(path string) bool {
	name, path, inItems := strings.Cut(path, ".")
	var shown []*formComponent
	shownComponents(f.components, f.operation, &shown)
	for _, component := range shown {
		if component.name == name {
			hidden, _ := component.expressions(f.submitted)
			return hidden || inItems && f.isEveryItem(component, path, (*formState).isHidden)
		}
	}

	return true
}

// isDisabled reports whether the page shows the field at path disabled.
func (f *formState) isDisabled(path string) bool {
	name, path, inItems := strings.Cut(path, ".")
	if f.unsettled[name] {
		return true
	}
	component := findComponent(f.components, name)
	if component == nil {
		return false
	}
	_, disabled := component.expressions(f.submitted)

	return component.isDisabledOn(f.operation) || disabled || inItems && f.isEveryItem(component, path, (*formState).isDisabled)
}

// isEveryItem reports whether holds of the field at path under list in each item of the list that
// has it, or in the one that the user would add when none does. An item is a form of its own: its
// fields' expressions read its values (itemStore in packages/react).
func (f *formState) isEveryItem(list *formComponent, path string, holds func(*formState, string) bool) bool {
	children, block := list.children, ""
	if list.kind == "Builder" {
		block, path, _ = strings.Cut(path, ".")
		children = list.blocks[block]
	}
	items, _ := f.values[list.name].([]any)
	found := false
	for _, item := range items {
		values, _ := item.(map[string]any)
		if list.kind == "Builder" {
			if values["type"] != block {
				continue
			}
			values, _ = values["data"].(map[string]any)
		}
		if values == nil {
			continue
		}
		found = true
		if !holds(startForm(children, f.operation, values), path) {
			return false
		}
	}

	return found || holds(startForm(children, f.operation, nil), path)
}

// findComponent returns the component name among components, inside a layout or not.
func findComponent(components []*formComponent, name string) *formComponent {
	for _, component := range components {
		if component.name == name {
			return component
		}
		if found := findComponent(component.nested(), name); found != nil {
			return found
		}
	}

	return nil
}

// initialValues returns the values that fields start with, record's or, without one, their defaults,
// as the browser's form store gives them (initialValues in packages/core/src/form-values.ts).
func initialValues(fields []*formComponent, record map[string]any) map[string]any {
	values := map[string]any{}
	for _, field := range fields {
		var value any
		var ok bool
		if record != nil {
			value, ok = record[field.name]
			value, ok = initialValue(field, value, ok)
		} else {
			value, ok = startValue(field)
		}
		if ok {
			values[field.name] = value
		}
	}

	return values
}

// startValue returns the value that field starts with on a form without a record: its default, or as
// many blank items as a repeater's DefaultItems or MinItems asks for.
func startValue(field *formComponent) (any, bool) {
	value, present := field.props["default"]
	switch {
	case field.kind == "Repeater":
		least, _ := field.props["minItems"].(float64)
		count, _ := field.props["defaultItems"].(float64)
		if count = max(count, least); count > 0 {
			items := make([]any, int(count))
			for i := range items {
				items[i] = initialValues(shownFields(field.children, ""), nil)
			}
			return items, true
		}
	case field.kind == "TextInput" && field.props["type"] == "password":
		text, _ := value.(string)
		return textValue(field.props, text), true
	}

	return initialValue(field, value, present)
}

// initialItem returns item, the values of one item of a list whose form is children, as the list
// starts with it.
func initialItem(item any, children []*formComponent) any {
	values, ok := item.(map[string]any)
	if !ok {
		return item
	}
	started := maps.Clone(values)
	maps.Copy(started, initialValues(shownFields(children, ""), values))

	return started
}

// initialBlock returns item, a block of the list builder, as the list starts with it.
func initialBlock(item any, builder *formComponent) any {
	block, _ := item.(map[string]any)
	name, _ := block["type"].(string)
	children, ok := builder.blocks[name]
	if !ok {
		return item
	}
	data, ok := block["data"].(map[string]any)
	if !ok {
		data = map[string]any{}
	}
	started := maps.Clone(block)
	started["data"] = initialItem(data, children)

	return started
}

// initialValue returns the value that component starts with, as the browser's form store gives it
// (initialValue in packages/core/src/form-values.ts), from value, its record's or its default,
// when present: a switch is a boolean, a number input a number, a list a list, whose items start as
// their own fields do, a text a string, and no value nil. A Hidden field without a value has none,
// as it submits nothing.
func initialValue(component *formComponent, value any, present bool) (any, bool) {
	field := component.props
	text := func() string {
		switch value := value.(type) {
		case nil:
			return ""
		case string:
			return value
		default:
			encoded, _ := json.Marshal(value)
			return string(encoded)
		}
	}
	list := func() any {
		if items, ok := value.([]any); ok {
			return items
		}
		return []any{}
	}
	filled := func() any {
		if text, ok := value.(string); ok && text != "" {
			return text
		}
		return nil
	}
	items := func(initial func(item any) any) any {
		started := []any{}
		list, _ := value.([]any)
		for _, item := range list {
			started = append(started, initial(item))
		}
		return started
	}
	multiple := field["multiple"] == true
	switch kind := component.kind; {
	case kind == "TextInput" && field["type"] == "number":
		switch value := value.(type) {
		case float64:
			return value, true
		case string:
			return numberValue(value), true
		}
		return nil, true
	case kind == "TextInput" && field["type"] == "password":
		return textValue(field, ""), true
	case kind == "TextInput", kind == "Textarea", kind == "ColorPicker", kind == "OneTimeCodeInput":
		return textValue(field, text()), true
	case (kind == "Select" || kind == "ToggleButtons") && multiple:
		return list(), true
	case kind == "Select", kind == "Radio", kind == "ToggleButtons", kind == "TreeSelect":
		if value == "" {
			return nil, true
		}
		return value, true
	case kind == "Toggle", kind == "Checkbox":
		return value == true, true
	case kind == "DateTimePicker", kind == "TimePicker":
		return filled(), true
	case kind == "TagsInput", kind == "CheckboxList", kind == "FileUpload" && multiple:
		return list(), true
	case kind == "FileUpload":
		return filled(), true
	case kind == "KeyValue":
		if pairs, ok := value.(map[string]any); ok {
			return pairs, true
		}
		return map[string]any{}, true
	case kind == "RichEditor" && field["json"] == true:
		document, _ := value.(map[string]any)
		if document == nil {
			return nil, true
		}
		return document, true
	case kind == "RichEditor", kind == "MarkdownEditor", kind == "CodeEditor":
		source, _ := value.(string)
		return textValue(field, source), true
	case kind == "Slider":
		return sliderValue(field, value), true
	case kind == "Repeater":
		return items(func(item any) any { return initialItem(item, component.children) }), true
	case kind == "Builder":
		return items(func(item any) any { return initialBlock(item, component) }), true
	case kind == "Hidden":
		return value, present
	}

	return value, true
}

// textValue returns a text's value: nil for an empty text of a nullable column, so that clearing
// it stores no value.
func textValue(field map[string]any, text string) any {
	if field["nullable"] == true && text == "" {
		return nil
	}

	return text
}

// sliderValue returns a slider's value: its number, or its range's two ends, which start at its
// bounds unless the column is nullable.
func sliderValue(field map[string]any, value any) any {
	number := func(value any) (float64, bool) {
		if text, ok := value.(string); ok {
			value = numberValue(text)
		}
		number, ok := value.(float64)
		return number, ok
	}
	start := field["minValue"]
	if field["range"] == true {
		start = []any{field["minValue"], field["maxValue"]}
		if ends, _ := value.([]any); len(ends) == 2 {
			from, hasFrom := number(ends[0])
			to, hasTo := number(ends[1])
			if hasFrom && hasTo {
				return []any{from, to}
			}
		}
	} else if number, ok := number(value); ok {
		return number
	}
	if field["nullable"] == true {
		return nil
	}

	return start
}

// numberValue returns a number input's value from its text: a number, or nil when it is empty.
// Text that isn't a number, or an integer that a double can't hold exactly, stays as typed.
func numberValue(text string) any {
	const maxSafeInteger = 1<<53 - 1
	trimmed := strings.TrimSpace(text)
	if trimmed == "" {
		return nil
	}
	number, err := strconv.ParseFloat(trimmed, 64)
	if err != nil || math.IsInf(number, 0) || math.IsNaN(number) || number == math.Trunc(number) && math.Abs(number) > maxSafeInteger {
		return text
	}

	return number
}

// findField returns the field at path among components, inside a layout or not: a field's name, an
// item's field's under its repeater, as speakers.headshot, or a block's under its builder, as
// sections.sponsor.logo.
func findField(components []any, path string) map[string]any {
	name, path, inItems := strings.Cut(path, ".")
	field := namedField(components, name)
	if field == nil || !inItems {
		return field
	}
	switch field["component"] {
	case "Repeater":
		children, _ := field["children"].([]any)
		return findField(children, path)
	case "Builder":
		name, path, _ := strings.Cut(path, ".")
		blocks, _ := field["blocks"].([]any)
		for _, item := range blocks {
			if block, _ := item.(map[string]any); block["name"] == name {
				children, _ := block["children"].([]any)
				return findField(children, path)
			}
		}
	}

	return nil
}

// namedField returns the field name among components, or among a layout's children.
func namedField(components []any, name string) map[string]any {
	for _, item := range components {
		component, _ := item.(map[string]any)
		if component["name"] == name {
			return component
		}
		if component["component"] == "Repeater" {
			continue
		}
		children, _ := component["children"].([]any)
		if found := namedField(children, name); found != nil {
			return found
		}
	}

	return nil
}

// fieldPaths adds the paths of the fields among components, under prefix, to paths, as findField
// takes them.
func fieldPaths(components []any, prefix string, paths *[]string) {
	for _, item := range components {
		component, _ := item.(map[string]any)
		within := prefix
		if name, ok := component["name"].(string); ok {
			*paths = append(*paths, prefix+name)
			if kind := component["component"]; kind == "Repeater" || kind == "Builder" {
				within = prefix + name + "."
			}
		}
		children, _ := component["children"].([]any)
		fieldPaths(children, within, paths)
		blocks, _ := component["blocks"].([]any)
		for _, item := range blocks {
			block, _ := item.(map[string]any)
			children, _ := block["children"].([]any)
			fieldPaths(children, fmt.Sprintf("%s%v.", within, block["name"]), paths)
		}
	}
}

// Resource is a resource's list, by its URL, such as /admin/forge/posts, under which a panel
// serves the resource's pages and the requests of its form. Its requests send JSON, as the
// browser's forms do, and check what they read against the contract.
type Resource struct {
	url string
	// page and version are the URL and the asset version of the page whose form sends the
	// requests, or "".
	page, version string
}

// ResourceAt returns the resource whose list is at url, such as /admin/forge/posts.
func ResourceAt(url string) Resource {
	return Resource{url: strings.TrimSuffix(url, "/")}
}

// SubmittedFrom returns the resource whose requests page's form sends: Inertia visits from page,
// which a validation error redirects back to, with the errors in the page's props for
// [FormPage.AssertHasFormErrors], rather than a 422 with the errors as JSON.
func (r Resource) SubmittedFrom(t testing.TB, page *webtest.Response) Resource {
	t.Helper()
	p, err := readPage(page)
	if err != nil || page.Request == nil {
		t.Fatalf("the form's page isn't one that a panel rendered: %v", err)
	}
	r.page, r.version = page.Request.URL.RequestURI(), p.Version

	return r
}

// Store creates a record from input, as the create page's form sends it, from browser.
func (r Resource) Store(t testing.TB, browser *webtest.Client, input map[string]any) *webtest.Response {
	t.Helper()

	return r.send(t, browser, http.MethodPost, r.url, input)
}

// Update saves the record whose route key is key from input, as the edit page's form sends it,
// from browser.
func (r Resource) Update(t testing.TB, browser *webtest.Client, key any, input map[string]any) *webtest.Response {
	t.Helper()

	return r.send(t, browser, http.MethodPatch, r.url+"/"+url.PathEscape(fmt.Sprint(key)), input)
}

// Autosave saves the record whose route key is key from input, as the edit page of a resource
// that autosaves does on its own, from browser: with no toast, back to the edit page.
func (r Resource) Autosave(t testing.TB, browser *webtest.Client, key any, input map[string]any) *webtest.Response {
	t.Helper()

	return r.send(t, browser, http.MethodPatch, r.url+"/"+url.PathEscape(fmt.Sprint(key))+"?_autosave=1", input)
}

// FormState returns a change of a live field of the create form, whose state before the change
// is state, which runs the field's AfterStateUpdated once [FormState.Set] names the field:
//
//	posts.FormState(map[string]any{"title": "Rust in 2027"}).
//		Set("category_id", 3).
//		Send(t, editor).
//		AssertSet("subcategory_id", nil)
func (r Resource) FormState(state map[string]any) *FormState {
	return &FormState{url: r.url + "/form-state", state: maps.Clone(state)}
}

// send sends input as JSON with method to target, and checks the response against the contract.
func (r Resource) send(t testing.TB, browser *webtest.Client, method, target string, input map[string]any) *webtest.Response {
	t.Helper()
	body, err := json.Marshal(input)
	if err != nil {
		t.Fatalf("the form's input isn't JSON: %v", err)
	}
	client := browser.WithHeader("Accept", "application/json")
	if r.page != "" {
		client = browser.From(r.page).
			WithHeader("X-Inertia", "true").
			WithHeader("X-Inertia-Version", r.version).
			WithHeader("Accept", "text/html, application/xhtml+xml")
	}
	var response *webtest.Response
	if method == http.MethodPost {
		response = client.PostBody(target, "application/json", body)
	} else {
		response = client.PatchBody(target, "application/json", body)
	}
	checkResponse(t, response)

	return response
}

// checkResponse fails t when response, a page or the JSON answer to a write, isn't what the
// contract describes.
func checkResponse(t testing.TB, response *webtest.Response) {
	t.Helper()
	var problems []string
	switch {
	case response.Header.Get("X-Inertia") != "" || pageScript.MatchString(response.Body):
		p, err := readPage(response)
		if err != nil {
			t.Fatal(err)
		}
		problems = checkPage(p, false)
	case response.Status == http.StatusUnprocessableEntity && strings.HasPrefix(response.Header.Get("Content-Type"), "application/json"):
		if err := Validate("errors.schema.json#/$defs/ValidationErrorResponse", []byte(response.Body)); err != nil {
			problems = append(problems, err.Error())
		}
	case response.Status >= http.StatusBadRequest && strings.HasPrefix(response.Header.Get("Content-Type"), "application/json"):
		if err := Validate("errors.schema.json#/$defs/ErrorResponse", []byte(response.Body)); err != nil {
			problems = append(problems, err.Error())
		}
	}
	if len(problems) > 0 {
		t.Errorf("the answer %d:\n%s", response.Status, strings.Join(problems, "\n"))
	}
}

// FormState is a change of a live field of a resource's form, which sends the form's state to the
// field's AfterStateUpdated as the browser does. It starts from the create page's state, which
// [FormState.Record] turns into the edit page's.
type FormState struct {
	url   string
	key   string
	field string
	state map[string]any
}

// Record sends the state of the edit page of the record whose route key is key, which the policy
// must let the user update.
func (f *FormState) Record(key any) *FormState {
	f.key = fmt.Sprint(key)

	return f
}

// Set changes the field name to value, as the user does, which is the field whose
// AfterStateUpdated runs: the last one changed, when called again.
func (f *FormState) Set(name string, value any) *FormState {
	f.state[name] = value
	f.field = name

	return f
}

// Send sends the change from browser, and returns its answer, which an error answers as any
// other, such as a 403.
func (f *FormState) Send(t testing.TB, browser *webtest.Client) *FormStateResponse {
	t.Helper()
	if f.field == "" {
		t.Fatal("a form state request changes a live field: call Set with its name")
	}
	body := map[string]any{"action": "create", "field": f.field, "state": f.state}
	if f.key != "" {
		body["action"], body["key"] = "update", f.key
	}

	return &FormStateResponse{t: t, Response: browser.PostJSON(f.url, body)}
}

// FormStateResponse is the answer to a [FormState]: what the field's AfterStateUpdated changed in
// the form.
type FormStateResponse struct {
	// Response is the HTTP response, for the framework's assertions.
	Response *webtest.Response
	t        testing.TB
}

// Patch returns what the hook changed in the form, after checking it against the contract. It
// stops the test when the request failed, such as with a 403.
func (r *FormStateResponse) Patch() schema.FormStatePatch {
	r.t.Helper()
	if r.Response.Status != http.StatusOK {
		r.t.Fatalf("want the form's new state, but the request failed with %d: %s", r.Response.Status, r.Response.Body)
	}
	if err := Validate(DefinitionFormStatePatch, []byte(r.Response.Body)); err != nil {
		r.t.Fatalf("the form's new state: %v", err)
	}
	var patch schema.FormStatePatch
	if err := json.Unmarshal([]byte(r.Response.Body), &patch); err != nil {
		r.t.Fatalf("the form's new state doesn't read as one: %v", err)
	}

	return patch
}

// AssertSet fails the test unless the hook set the field name to value, as the field submits it.
func (r *FormStateResponse) AssertSet(name string, value any) *FormStateResponse {
	r.t.Helper()
	assertSet(r.t, r.Patch(), r.Response.Body, name, value)

	return r
}

// AssertNotSet fails the test when the hook changed the field name from what the user had.
func (r *FormStateResponse) AssertNotSet(name string) *FormStateResponse {
	r.t.Helper()
	assertNotSet(r.t, r.Patch(), r.Response.Body, name)

	return r
}

// FormAction returns a run of the form action name, an action beside a field of the create
// form, whose state the run reads and changes, as the browser sends it:
//
//	posts.FormAction("publish-now", map[string]any{"title": "Rust"}).
//		Record(5).
//		Send(t, editor).
//		AssertSet("published", true)
func (r Resource) FormAction(name string, state map[string]any) *FormAction {
	return &FormAction{url: r.url + "/form-actions/" + url.PathEscape(name), state: maps.Clone(state)}
}

// FormAction is a run of a form action, which sends the form's state as the browser does. It
// runs on the create page's form, which [FormAction.Record] turns into the edit page's.
type FormAction struct {
	url   string
	key   string
	state map[string]any
}

// Record runs the action on the edit page of the record whose route key is key, which the policy
// must let the user update.
func (a *FormAction) Record(key any) *FormAction {
	a.key = fmt.Sprint(key)

	return a
}

// Send runs the action from browser, and returns its answer, which an error answers as any other,
// such as a 404 for a field that the user doesn't see.
func (a *FormAction) Send(t testing.TB, browser *webtest.Client) *FormActionResponse {
	t.Helper()
	body := map[string]any{"action": "create", "state": a.state}
	if a.key != "" {
		body["action"], body["key"] = "update", a.key
	}

	return &FormActionResponse{t: t, Response: browser.PostJSON(a.url, body)}
}

// FormActionResponse is the answer to a [FormAction]: what the action changed in the form, the
// toast it shows and the page it leads to.
type FormActionResponse struct {
	// Response is the HTTP response, for the framework's assertions.
	Response *webtest.Response
	t        testing.TB
}

// Result returns what the action did, after checking it against the contract. It stops the test
// when the request failed, such as with a 404.
func (r *FormActionResponse) Result() schema.FormActionResult {
	r.t.Helper()
	if r.Response.Status != http.StatusOK {
		r.t.Fatalf("want the action's result, but the request failed with %d: %s", r.Response.Status, r.Response.Body)
	}
	if err := Validate(DefinitionFormActionResult, []byte(r.Response.Body)); err != nil {
		r.t.Fatalf("the action's result: %v", err)
	}
	var result schema.FormActionResult
	if err := json.Unmarshal([]byte(r.Response.Body), &result); err != nil {
		r.t.Fatalf("the action's result doesn't read as one: %v", err)
	}

	return result
}

// AssertSet fails the test unless the action set the field name to value, as the field submits
// it.
func (r *FormActionResponse) AssertSet(name string, value any) *FormActionResponse {
	r.t.Helper()
	assertSet(r.t, r.Result().FormStatePatch, r.Response.Body, name, value)

	return r
}

// AssertNotSet fails the test when the action changed the field name from what the user had.
func (r *FormActionResponse) AssertNotSet(name string) *FormActionResponse {
	r.t.Helper()
	assertNotSet(r.t, r.Result().FormStatePatch, r.Response.Body, name)

	return r
}

// AssertNotification fails the test unless the action shows a toast of status whose title is
// title.
func (r *FormActionResponse) AssertNotification(status schema.Status, title string) *FormActionResponse {
	r.t.Helper()
	toast := r.Result().Notification
	if toast == nil || toast.Status != status || toast.Title != title {
		r.t.Errorf("want a toast of status %s titled %q, but the action answered %s", status, title, r.Response.Body)
	}

	return r
}

// AssertRedirect fails the test unless the action leads to to.
func (r *FormActionResponse) AssertRedirect(to string) *FormActionResponse {
	r.t.Helper()
	if redirect := r.Result().Redirect; redirect == nil || *redirect != to {
		r.t.Errorf("want the action to lead to %s, but it answered %s", to, r.Response.Body)
	}

	return r
}

// assertSet fails t unless patch, which body holds, sets the field name to value.
func assertSet(t testing.TB, patch schema.FormStatePatch, body, name string, value any) {
	t.Helper()
	want, err := json.Marshal(value, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	got, set := patch.State[name]
	if set {
		var decoded any
		if err := json.Unmarshal(got, &decoded); err == nil {
			got, _ = json.Marshal(decoded, json.Deterministic(true))
		}
	}
	if !set || !slices.Equal(got, jsontext.Value(want)) {
		t.Errorf("want %s to be set to %s, but the form's changes are %s", name, want, body)
	}
}

// assertNotSet fails t when patch, which body holds, changes the field name.
func assertNotSet(t testing.TB, patch schema.FormStatePatch, body, name string) {
	t.Helper()
	if _, set := patch.State[name]; set {
		t.Errorf("want %s to be left as it was, but the form's changes are %s", name, body)
	}
}
