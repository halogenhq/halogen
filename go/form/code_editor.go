package form

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CodeEditor is a field that edits code, which it highlights in its
// language and keeps as written: as text in a text column, or parsed into a
// JSON column, which the editor shows indented.
type CodeEditor struct {
	field[*CodeEditor]

	language schema.Language
}

// NewCodeEditor returns an editor of the code that the column of field
// holds, a pointer to a field of the probe that the resource's form function
// receives: text, or JSON in a db.JSON column, whose text must be JSON:
//
//	form.NewCodeEditor(&s.StructuredData)
func NewCodeEditor[V any](field *V) *CodeEditor {
	c := &CodeEditor{}
	c.field = newField(c, field)

	return c
}

// Language highlights the code as language, such as schema.LanguageJSON,
// which also requires the text to be JSON.
func (c *CodeEditor) Language(language schema.Language) *CodeEditor {
	c.language = language

	return c
}

// Default sets the code the create page starts with, which a create also
// writes when the request leaves the field out.
func (c *CodeEditor) Default(code string) *CodeEditor {
	c.setDefault(code)

	return c
}

func (c *CodeEditor) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(c.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	_, isJSON := jsonInner(valueType(column.Type))
	if !isJSON && valueType(column.Type).Kind() != reflect.String {
		return schema.Component{}, nil, fmt.Errorf("the %s code editor edits text, which its column, a %s, isn't: use a string, or a db.JSON column for JSON", column.Column, column.Type)
	}
	var own []validation.Rule
	if isJSON || c.language == schema.LanguageJSON {
		own = append(own, rule.JSON)
	}
	defaulted := c.hasDefault
	if isJSON {
		// The default is the editor's text, which the JSON column can't hold
		// until it is parsed.
		c.hasDefault = false
	}
	resolved, err := c.resolve(probe, own...)
	c.hasDefault = defaulted
	if err != nil {
		return schema.Component{}, nil, err
	}
	editor := &schema.CodeEditor{FieldBase: resolved.base, Language: c.language}
	setFlags(map[**bool]bool{&editor.Nullable: isNullable(column.Type)})
	input := resolved.input
	if isJSON {
		if defaulted {
			code, err := json.Marshal(c.defaultValue)
			if err != nil {
				return schema.Component{}, nil, err
			}
			editor.Default, input.Default = code, code
		}
		input.Wire = reflect.TypeFor[string]()
		if isNullable(column.Type) {
			input.Wire = reflect.TypeFor[*string]()
		}
		input.Dehydrate = dehydrateCode
		input.Format = formatCode
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{CodeEditor: editor})

	return component, []bind.Input{input}, err
}

// dehydrateCode parses the editor's text into a JSON column, which holds
// its zero value for no text.
func dehydrateCode(wire, column reflect.Value) error {
	if wire.Kind() == reflect.Pointer {
		if wire.IsNil() {
			column.SetZero()
			return nil
		}
		wire = wire.Elem()
	}
	if strings.TrimSpace(wire.String()) == "" {
		column.SetZero()
		return nil
	}
	if column.Kind() == reflect.Pointer {
		column.Set(reflect.New(column.Type().Elem()))
	}

	return json.Unmarshal([]byte(wire.String()), column.Addr().Interface())
}

// formatCode writes a JSON column's value as the indented text that the
// editor shows.
func formatCode(stored jsontext.Value) (jsontext.Value, error) {
	if len(stored) == 0 || string(stored) == "null" {
		return stored, nil
	}
	indented := stored.Clone()
	if err := indented.Indent(jsontext.WithIndent("  ")); err != nil {
		return nil, err
	}

	return json.Marshal(string(indented))
}
