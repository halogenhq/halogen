package halogen

import (
	"context"
	"encoding"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"reflect"
	"slices"
	"strings"
	"time"

	"github.com/google/jsonschema-go/jsonschema"
	"go.laravel.com/date"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// writeSchema is what a write takes: the JSON Schema of each field by its name, and the fields that it requires.
type writeSchema struct {
	properties map[string]any
	required   []string
}

// document is the write's JSON Schema, which refuses a member that it doesn't name.
func (s writeSchema) document() map[string]any {
	document := map[string]any{"type": "object", "properties": s.properties, "additionalProperties": false}
	if len(s.required) > 0 {
		document["required"] = s.required
	}

	return document
}

// writeSchema is the form's fields that operation writes for the user, in the request's words, as the resource's
// description gives them. It answers too the fields that a create requires and that a program can't fill.
func (e exposed) writeSchema(ctx context.Context, operation schema.Operation) (writeSchema, []string, error) {
	if !e.resource.hasPages() {
		return e.resource.inputWriteSchema(), nil, nil
	}
	access, err := e.resource.fieldAccess(ctx)
	if err != nil {
		return writeSchema{}, nil, err
	}
	shown, err := e.resource.declaredFor(ctx)
	if err != nil {
		return writeSchema{}, nil, err
	}
	write, requires := writeSchemaOf(e.resource.resolved.inputs, fieldProps(shown.Form.Components), access, e.exposure().KeptOut, operation)

	return write, requires, nil
}

// inputSchema is what the action takes from the user, as its modal shows it to them. An upload comes through the
// panel's pages alone.
func inputSchema(ctx context.Context, action *bind.Action, shown schema.Action) (map[string]any, error) {
	access, err := bind.ResolveAccess(ctx, action.Inputs)
	if err != nil {
		return nil, err
	}
	write, _ := writeSchemaOf(action.Inputs, fieldProps(shown.Schema), access, nil, schema.OperationCreate)

	return write.document(), nil
}

// writesOf is the form's fields that operation writes under access, the zero Access for every field, in the words that
// the resource declares, as the API's document, which every user shares, gives them.
func (r *resource) writesOf(access bind.Access, exposure bind.Exposure, operation schema.Operation) (writeSchema, []string) {
	return writeSchemaOf(r.resolved.inputs, fieldProps(r.resolved.declared.Form.Components), access, exposure.KeptOut, operation)
}

// writeSchemaOf describes inputs by their props, without those that kept holds, the current password, the uploads, which
// only the panel's pages send, and on an update the fields that access locks.
func writeSchemaOf(inputs []bind.Input, props map[string]map[string]jsontext.Value, access bind.Access, kept *bind.KeptOut, operation schema.Operation) (writeSchema, []string) {
	write := writeSchema{properties: map[string]any{}}
	var requires []string
	creates := operation == schema.OperationCreate
	for _, input := range inputs {
		column := input.Field.Column
		if access.IsHidden(column) || input.CurrentPassword || !input.Writes(operation) || slices.Contains(input.HiddenOn, operation) || creates && input.FillOnCreate != nil {
			continue
		}
		required := creates && slices.Contains(input.RequiredOn, operation)
		if kept.Holds(column) || input.Upload != nil || handsFiles(input) || !creates && access.IsLocked(column) {
			if required {
				requires = append(requires, column)
			}
			continue
		}
		write.properties[column] = fieldSchema(input, props[column], access)
		if required {
			write.required = append(write.required, column)
		}
	}

	return write, requires
}

func (r *resource) inputFor(column string) (bind.Input, bool) {
	index := slices.IndexFunc(r.resolved.inputs, func(input bind.Input) bool { return input.Field.Column == column })
	if index < 0 {
		return bind.Input{}, false
	}

	return r.resolved.inputs[index], true
}

// The props of each field of a form by its name, through its layouts. A field's own children, such as a repeater's,
// are named within it.
func fieldProps(components []schema.Component) map[string]map[string]jsontext.Value {
	props := map[string]map[string]jsontext.Value{}
	for _, component := range components {
		if name := bind.FieldOf(component); name != "" {
			props[name] = component.Props
			continue
		}
		var children []schema.Component
		if value, ok := component.Props["children"]; ok && json.Unmarshal(value, &children) == nil {
			for name, own := range fieldProps(children) {
				props[name] = own
			}
		}
	}

	return props
}

// fieldSchema describes the JSON that a field takes: its type, from the Go type that it decodes into, with the label,
// the helper text, the default, the bounds and the options that its props show. A rule that no prop shows isn't
// described, and the form's rules check every value whatever the schema says. A list's items leave out the fields that
// access hides.
func fieldSchema(input bind.Input, props map[string]jsontext.Value, access bind.Access) map[string]any {
	described := typeSchema(input.WireType())
	if column := input.Field.Type; column != nil && column.Kind() != reflect.Pointer {
		withoutNull(described)
	}
	text := func(name string) string {
		var value string
		if raw, ok := props[name]; ok {
			_ = json.Unmarshal(raw, &value)
		}
		return value
	}
	number := func(name string) (float64, bool) {
		var value *float64
		if raw, ok := props[name]; ok {
			_ = json.Unmarshal(raw, &value)
		}
		return derefOr(value), value != nil
	}
	if label := text("label"); label != "" {
		described["title"] = label
	} else if input.Label != "" {
		described["title"] = input.Label
	}
	descriptions := []string{}
	if helper := text("helperText"); helper != "" {
		descriptions = append(descriptions, helper)
	}
	if input.Codes != nil {
		descriptions = append(descriptions, input.Codes.Description())
		offerCodes(described, input.Codes.Only)
	}
	if input.Describes != "" {
		descriptions = append(descriptions, input.Describes)
	}
	if len(descriptions) > 0 {
		described["description"] = strings.Join(descriptions, " ")
	}
	if input.Password {
		described["writeOnly"] = true
	}
	if raw, ok := props["default"]; ok && string(raw) != "null" {
		described["default"] = raw
	}
	for prop, keyword := range map[string]string{"maxLength": "maxLength", "minLength": "minLength", "maxValue": "maximum", "minValue": "minimum", "maxItems": "maxItems", "minItems": "minItems"} {
		// A rich editor's lengths count its text, which the markup makes longer.
		isOfText := input.Content != nil && (prop == "maxLength" || prop == "minLength")
		if value, ok := number(prop); ok && !isOfText {
			described[keyword] = value
		}
	}
	switch text("type") {
	case "email":
		described["format"] = "email"
	case "url":
		described["format"] = "uri"
	}
	if choices := optionChoices(props, kindOf(described)); len(choices) > 0 {
		var multiple bool
		if raw, ok := props["multiple"]; ok {
			_ = json.Unmarshal(raw, &multiple)
		}
		if multiple || kindOf(described) == "array" {
			described["items"] = map[string]any{"oneOf": choices}
		} else {
			if nullable(described) {
				choices = append(choices, map[string]any{"type": "null"})
			}
			described = map[string]any{"oneOf": choices, "title": described["title"]}
		}
	}
	if items := input.Items; items != nil {
		var children []schema.Component
		if raw, ok := props["children"]; ok {
			_ = json.Unmarshal(raw, &children)
		}
		item := itemSchema(input, fieldProps(children), access)
		if items.One {
			maps.Copy(described, item)
		} else {
			described["type"], described["items"] = "array", item
		}
	}

	return described
}

// A select of every code of a standard says which it is in words, since a list of them all would fill a program's tool.
func offerCodes(described map[string]any, only []string) {
	if len(only) == 0 {
		return
	}
	enum := make([]any, len(only))
	for i, code := range only {
		enum[i] = code
	}
	if kindOf(described) == "array" {
		described["items"] = map[string]any{"type": "string", "enum": enum}
		return
	}
	if nullable(described) {
		enum = append(enum, nil)
	}
	described["enum"] = enum
}

func derefOr(value *float64) float64 {
	if value == nil {
		return 0
	}

	return *value
}

// An item of a repeater holds the fields of its form, and a builder's block its type and the fields of the type's form.
func itemSchema(list bind.Input, props map[string]map[string]jsontext.Value, access bind.Access) map[string]any {
	items := list.Items
	object := func(kind bind.ItemKind) map[string]any {
		properties := map[string]any{}
		within := access.Items(list.Field.Column, kind.Block)
		for _, input := range kind.Inputs {
			column := input.Field.Column
			if input.Upload == nil && !handsFiles(input) && !input.CurrentPassword && !within.IsHidden(column) {
				properties[column] = fieldSchema(input, props[column], within)
			}
		}
		return map[string]any{"type": "object", "properties": properties}
	}
	if !items.Blocks {
		if len(items.Kinds) == 0 {
			return map[string]any{"type": "object"}
		}
		return object(items.Kinds[0])
	}
	blocks := []any{}
	for _, kind := range items.Kinds {
		blocks = append(blocks, map[string]any{
			"type":       "object",
			"properties": map[string]any{"type": map[string]any{"const": kind.Block}, "data": object(kind)},
			"required":   []string{"type", "data"},
		})
	}

	return map[string]any{"oneOf": blocks}
}

// The options that a choice field lets a write choose: those under a select's headings too, and none that it disables.
func optionChoices(props map[string]jsontext.Value, kind string) []any {
	var options []schema.SelectOption
	if raw, ok := props["options"]; ok && json.Unmarshal(raw, &options) != nil {
		return nil
	}
	var groups []schema.OptionGroup
	if raw, ok := props["optionGroups"]; ok && json.Unmarshal(raw, &groups) == nil {
		for _, group := range groups {
			options = append(options, group.Options...)
		}
	}
	var disabled []string
	if raw, ok := props["disabledOptions"]; ok {
		_ = json.Unmarshal(raw, &disabled)
	}

	return choicesOf(slices.DeleteFunc(options, func(option schema.SelectOption) bool { return slices.Contains(disabled, option.Value) }), kind)
}

// An option's value is text on the wire, and its JSON is the value of the field's own type.
func choicesOf(options []schema.SelectOption, kind string) []any {
	choices := make([]any, 0, len(options))
	for _, option := range options {
		var value any = option.Value
		switch kind {
		case "integer", "number", "boolean":
			var typed any
			if json.Unmarshal([]byte(option.Value), &typed) == nil {
				value = typed
			}
		}
		choices = append(choices, map[string]any{"const": value, "title": option.Label})
	}

	return choices
}

// The type that a schema takes besides null, or "" for none or several.
func kindOf(described map[string]any) string {
	switch kind := described["type"].(type) {
	case string:
		return kind
	case []any:
		var kinds []string
		for _, named := range kind {
			if name, ok := named.(string); ok && name != "null" {
				kinds = append(kinds, name)
			}
		}
		if len(kinds) == 1 {
			return kinds[0]
		}
	}

	return ""
}

// Go reads null as an empty list or map, which a column that isn't nullable doesn't hold.
func withoutNull(described map[string]any) {
	if kind := kindOf(described); kind == "array" || kind == "object" {
		described["type"] = kind
	}
}

func nullable(described map[string]any) bool {
	types, _ := described["type"].([]any)

	return slices.Contains(types, any("null"))
}

// typeSchema is the JSON Schema of the JSON that t decodes, as the JSON Schema package infers it: a pointer, a slice or
// a map takes null too. A type that it can't describe takes any value.
func typeSchema(t reflect.Type) map[string]any {
	described := map[string]any{}
	if t == nil {
		return described
	}
	own := map[reflect.Type]*jsonschema.Schema{}
	writesOwnJSON(t, own, map[reflect.Type]bool{})
	inferred, err := jsonschema.ForType(t, &jsonschema.ForOptions{IgnoreInvalidTypes: true, TypeSchemas: own})
	if err != nil {
		return described
	}
	if remarshal(inferred, &described) != nil {
		return map[string]any{}
	}

	return described
}

// describedRecords are the JSON Schemas of a list's row and of the record alone, as a program reads them through
// exposure where it sets no representation. What each user may see differs, so no attribute is required.
func (r *resource) describedRecords(exposure bind.Exposure) (row, record map[string]any) {
	describe := func(properties map[string]any, name string, described map[string]any) {
		if exposure.KeptOut.Holds(name) {
			return
		}
		if described == nil {
			// A program kept from a field reads nothing that a function of the host's computes.
			if exposure.KeptOut != nil {
				return
			}
			described = map[string]any{}
		}
		properties[name] = described
	}
	row, record = map[string]any{}, map[string]any{}
	// A lens's rows hold the attributes of its own columns.
	for _, list := range append([]*resource{r}, r.resolved.lensLists...) {
		for _, name := range list.resolved.indexColumns {
			described := list.columnSchema(name)
			if slices.ContainsFunc(list.resolved.list.Images, func(image bind.ImageColumn) bool { return image.Name == name }) {
				described = addressSchema(described)
			}
			describe(row, name, described)
		}
	}
	for _, name := range r.namingColumns() {
		describe(record, name, r.columnSchema(name))
	}
	entries := r.resolved.entries.form
	if r.resolved.entries.infolist != nil {
		entries = r.resolved.entries.infolist.Entries
	} else {
		for _, input := range recordInputs(r.resolved.inputs) {
			if input.Password || input.CurrentPassword {
				continue
			}
			described := readSchema(input.WireType())
			if input.Format != nil && input.Wire == nil {
				described = map[string]any{}
			}
			if holdsFiles(input) {
				described = addressSchema(described)
			}
			describe(record, input.Field.Column, described)
		}
	}
	for _, entry := range entries {
		if entry.Lazy == "" && !entry.IsHiddenOn(schema.OperationView) {
			described := entrySchema(entry)
			if entry.Files != nil && described != nil {
				if described = addressSchema(described); entry.ListsDetails {
					described = map[string]any{"type": "array", "items": filesSchema()}
				}
			}
			describe(record, entry.Name, described)
		}
	}
	open := func(properties map[string]any) map[string]any {
		return map[string]any{"type": "object", "properties": properties}
	}

	return open(row), open(record)
}

// addressSchema is described, the schema of a file's path or of a list of them, for the addresses that a program reads.
func addressSchema(described map[string]any) map[string]any {
	address := map[string]any{"type": "string", "format": "uri"}
	if kindOf(described) == "array" {
		return map[string]any{"type": described["type"], "items": address}
	}
	address["type"] = []any{"string", "null"}

	return address
}

// filesSchema is the schema of a file as an entry that lists files shows it.
func filesSchema() map[string]any {
	described := readSchema(reflect.TypeFor[schema.FileDetails]())
	properties, _ := described["properties"].(map[string]any)
	for _, name := range []string{"url", "downloadUrl"} {
		properties[name] = map[string]any{"type": "string", "format": "uri"}
	}

	return described
}

// columnSchema is the JSON Schema of what a list's row holds under name, nil for a value that a function computes.
func (r *resource) columnSchema(name string) map[string]any {
	if slices.ContainsFunc(r.resolved.list.Computed, func(computed bind.Computed) bool { return computed.Name == name }) {
		return nil
	}
	for _, aggregate := range r.resolved.list.Aggregates {
		if aggregate.Field.Column == name {
			return aggregateSchema(aggregate)
		}
	}
	if slices.ContainsFunc(r.resolved.list.Trends, func(trend bind.Trend) bool { return trend.Field.Column == name }) {
		return readSchema(reflect.TypeFor[[]float64]())
	}
	if related, ok := r.resolved.list.RelatedTypes[name]; ok {
		return relatedSchema(related)
	}
	if field, ok := bind.ColumnField(r.model.Type(), name); ok {
		return readSchema(field.Type)
	}

	return map[string]any{}
}

func entrySchema(entry bind.Entry) map[string]any {
	switch {
	case entry.Aggregate != nil:
		return aggregateSchema(*entry.Aggregate)
	case entry.Type != nil && len(entry.Relations) > 0:
		return relatedSchema(entry.Type)
	case entry.Type != nil:
		return readSchema(entry.Type)
	case len(entry.Relations) > 0:
		return map[string]any{}
	}

	return nil
}

func aggregateSchema(aggregate bind.Aggregate) map[string]any {
	switch aggregate.Fn {
	case "count":
		return map[string]any{"type": "integer", "minimum": 0}
	case "exists":
		return map[string]any{"type": "boolean"}
	case "max", "min":
		return relatedSchema(aggregate.Field.Type)
	}

	// A decimal's is text, and one of no records null.
	return map[string]any{"type": []any{"number", "string", "null"}}
}

// A record may relate none, or one that the user may not see.
func relatedSchema(t reflect.Type) map[string]any {
	if t.Kind() != reflect.Slice && t.Kind() != reflect.Pointer {
		t = reflect.PointerTo(t)
	}

	return readSchema(t)
}

// readSchema is the JSON Schema of a value of type t as a program reads it: an integer past what a JavaScript number
// holds exactly is its text.
func readSchema(t reflect.Type) map[string]any {
	described := typeSchema(t)
	orText(described)

	return described
}

func orText(value any) {
	switch value := value.(type) {
	case map[string]any:
		_, least := value["minimum"]
		_, most := value["maximum"]
		if !least || !most {
			switch kinds := value["type"].(type) {
			case string:
				if kinds == "integer" {
					value["type"] = []any{kinds, "string"}
				}
			case []any:
				if slices.Contains(kinds, any("integer")) {
					value["type"] = append(kinds, "string")
				}
			}
		}
		for _, member := range value {
			orText(member)
		}
	case []any:
		for _, item := range value {
			orText(item)
		}
	}
}

var (
	jsonMarshaler   = reflect.TypeFor[json.Marshaler]()
	jsonMarshalerTo = reflect.TypeFor[json.MarshalerTo]()
	textMarshaler   = reflect.TypeFor[encoding.TextMarshaler]()
)

// The JSON Schema package reads a struct's fields, where a type that writes its own JSON knows its shape alone, so such
// a type takes any value, but for the framework's decimal, which writes a string such as "19.99", and the types that
// the package knows.
func writesOwnJSON(t reflect.Type, own map[reflect.Type]*jsonschema.Schema, seen map[reflect.Type]bool) {
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if seen[t] {
		return
	}
	seen[t] = true
	// RFC 3339 with an offset, and a calendar date alone, as a picker sends them.
	switch t {
	case reflect.TypeFor[time.Time]():
		own[t] = &jsonschema.Schema{Type: "string", Format: "date-time"}
		return
	case reflect.TypeFor[date.Date]():
		own[t] = &jsonschema.Schema{Type: "string", Format: "date"}
		return
	}
	if t == reflect.TypeFor[numeric.Decimal]() {
		own[t] = &jsonschema.Schema{Type: "string"}
		return
	}
	if t == reflect.TypeFor[form.Secret]() {
		own[t] = &jsonschema.Schema{Type: "string", WriteOnly: true}
		return
	}
	for _, marshaler := range []reflect.Type{jsonMarshaler, jsonMarshalerTo, textMarshaler} {
		if t.Implements(marshaler) || reflect.PointerTo(t).Implements(marshaler) {
			// Every type by name, null among them, since the package narrows an empty schema to null for a pointer.
			own[t] = &jsonschema.Schema{Types: []string{"null", "boolean", "object", "array", "number", "string"}}
			return
		}
	}
	switch t.Kind() {
	case reflect.Struct:
		for i := range t.NumField() {
			if field := t.Field(i); field.IsExported() {
				writesOwnJSON(field.Type, own, seen)
			}
		}
	case reflect.Slice, reflect.Array, reflect.Map:
		writesOwnJSON(t.Elem(), own, seen)
	}
}
