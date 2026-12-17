package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"strconv"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// suggestedValue is a value that the model suggests for a field of the user's form, or for an item's field by its
// path, as chapters.2.title.
//
//nolint:unused // The run's suggest-edits tool, T56.7's, reads it.
type suggestedValue struct {
	Field string         `json:"field"`
	Value jsontext.Value `json:"value"`
}

// checkSuggestions checks values that the assistant suggests for the user's form of record, whose route key is key, or
// of a create when record is nil, as that form's input beside the rest of its values, which the browser sent. Each
// names a field that the write takes from the user. Nothing is saved: the user accepts a suggestion into the form, and
// saves it. A field that the user can't fill, an item that the form doesn't hold and a value that the field's rules
// refuse fail with an input error that names each path.
//
//nolint:unused // The run's suggest-edits tool, T56.7's, calls it.
func (e exposed) checkSuggestions(r *web.Request, record any, key *schema.RecordKey, values map[string]jsontext.Value, suggested []suggestedValue) (schema.EditSuggestions, error) {
	r = e.within(r)
	operation, ability := schema.OperationCreate, schema.RecordAbility("")
	if record != nil {
		operation, ability = schema.OperationEdit, schema.RecordAbilityUpdate
	}
	takes, _, err := e.writeSchema(r, operation)
	if err != nil {
		return schema.EditSuggestions{}, err
	}
	input := map[string]jsontext.Value{}
	for name, value := range values {
		if _, ok := takes.properties[name]; ok {
			input[name] = value
		}
	}
	var invalid validation.Errors
	var suggestions []schema.EditSuggestion
	var only []string
	for _, suggestion := range suggested {
		name, _, _ := strings.Cut(suggestion.Field, ".")
		property, ok := takes.properties[name]
		if !ok {
			invalid.Add(suggestion.Field, fmt.Sprintf("`%s` isn't a field that the user may fill.", name))
			continue
		}
		if !place(input, suggestion.Field, suggestion.Value) {
			invalid.Add(suggestion.Field, fmt.Sprintf("`%s` isn't an item of the user's form.", suggestion.Field))
			continue
		}
		label := name
		if described, ok := property.(map[string]any); ok {
			if title, ok := described["title"].(string); ok && title != "" {
				label = title
			}
		}
		suggestions = append(suggestions, schema.EditSuggestion{Field: suggestion.Field, Label: label, Value: suggestion.Value})
		only = append(only, suggestion.Field)
	}
	if len(invalid) > 0 {
		return schema.EditSuggestions{}, &web.InputError{Fields: invalid}
	}
	writes, err := e.pages().writes(r, record, ability)
	if err != nil {
		return schema.EditSuggestions{}, err
	}
	checked := write{kind: writeProgram, values: input, check: &validate.Precognition{Only: only, Named: true}}
	if record == nil {
		_, err = writes.store(r, checked)
	} else {
		err = writes.update(r, record, checked)
	}
	switch {
	case errors.Is(err, errPrecognitionValid):
		return schema.EditSuggestions{Resource: e.resource.labels.Slug, Key: key, Suggestions: suggestions}, nil
	case err == nil:
		return schema.EditSuggestions{}, errors.New("halogen: a check of suggestions saved: a resource's writes must stop once the input is valid")
	default:
		return schema.EditSuggestions{}, err
	}
}

// place puts value at path in values: a field's name, or an item's field under its list and index, as chapters.2.title.
// The item must be there already.
func place(values map[string]jsontext.Value, path string, value jsontext.Value) bool {
	name, rest, nested := strings.Cut(path, ".")
	if !nested {
		values[name] = value
		return true
	}
	held, ok := values[name]
	if !ok {
		return false
	}
	var at any
	if err := json.Unmarshal(held, &at); err != nil {
		return false
	}
	var inner any
	if err := json.Unmarshal(value, &inner); err != nil {
		return false
	}
	steps := strings.Split(rest, ".")
	parent := at
	for _, step := range steps[:len(steps)-1] {
		switch node := parent.(type) {
		case []any:
			index, err := strconv.Atoi(step)
			if err != nil || index < 0 || index >= len(node) {
				return false
			}
			parent = node[index]
		case map[string]any:
			if parent, ok = node[step]; !ok {
				return false
			}
		default:
			return false
		}
	}
	item, ok := parent.(map[string]any)
	if !ok {
		return false
	}
	item[steps[len(steps)-1]] = inner
	encoded, err := json.Marshal(at)
	if err != nil {
		return false
	}
	values[name] = encoded

	return true
}
