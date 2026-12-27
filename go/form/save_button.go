package form

import (
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"slices"

	"go.laravel.com/str"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// SaveButton is a button beside a form's own save, which saves the form with
// some of its fields set, such as Publish. The server sets the values, under
// each field's own rules and access. A user who may not change one of the
// fields gets no button, nor does one whose form holds the values already.
type SaveButton struct {
	pane[*SaveButton]

	name     string
	label    string
	labelKey *i18n.Label
	sets     []setValue
}

type setValue struct {
	ptr, value any
}

// NewSaveButton returns a button that a save's _button query names name:
//
//	form.New(...).SaveButtons(form.NewSaveButton("publish").Set(&a.Status, models.StatusPublished))
//
// Its label is the words of its name, as "Publish", unless it has a Label.
func NewSaveButton(name string) *SaveButton {
	b := &SaveButton{name: name}
	b.self, b.site = b, callsite.Here()

	return b
}

// Label sets what the button says.
func (b *SaveButton) Label[T i18n.Words](label T) *SaveButton {
	b.label, b.labelKey = messages.WordsOf(label)

	return b
}

// Set gives field's field value as the button saves the form. Call it once
// for each field.
func (b *SaveButton) Set[V any](field *V, value V) *SaveButton {
	b.sets = append(b.sets, setValue{ptr: field, value: value})

	return b
}

// SaveButtons adds buttons after the form's own save, each of which saves
// the form with some of its fields set. The Enter key and the save shortcut
// stay with the form's own. The form of a resource or of a relation manager
// takes them.
func (f *Form) SaveButtons(buttons ...*SaveButton) *Form {
	f.saveButtons = append(f.saveButtons, buttons...)

	return f
}

func (b *SaveButton) bind(probe *bind.Probe, inputs []bind.Input) (bind.SaveButton, error) {
	what := fmt.Sprintf("the save button %s", b.name)
	shown, err := b.visibility(probe, visibility{}, what)
	problems := []error{err}
	if b.name == "" {
		problems = append(problems, errors.New("a save button has no name"))
	}
	if len(b.sets) == 0 {
		problems = append(problems, fmt.Errorf("%s sets nothing, as the form's own save does: give it a field with Set", what))
	}
	values := map[string]jsontext.Value{}
	for _, set := range b.sets {
		column, value, err := set.bind(probe, inputs)
		if err != nil {
			problems = append(problems, fmt.Errorf("%s: %w", what, err))
			continue
		}
		values[column] = value
	}

	return bind.SaveButton{
		Schema:     schema.SaveButton{Visibility: shown.schema(), Name: b.name, Label: cmp.Or(b.label, str.UpperFirst(names.LabelsOf(b.name).Model)), Values: values},
		Label:      bind.MessageOf(b.labelKey),
		VisibleFor: b.visibleFor,
	}, errors.Join(problems...)
}

// The value is the column's, which the field shows as it shows the record's.
func (s setValue) bind(probe *bind.Probe, inputs []bind.Input) (string, jsontext.Value, error) {
	field, err := probe.Resolve(s.ptr)
	if err != nil {
		return "", nil, err
	}
	column := field.Column
	held := func(input bind.Input) bool { return input.Field.Column == column }
	at := slices.IndexFunc(inputs, func(input bind.Input) bool {
		return held(input) && slices.ContainsFunc(saves, input.Writes)
	})
	switch {
	case at < 0 && slices.ContainsFunc(inputs, held):
		return "", nil, fmt.Errorf("it sets the %s field, which no page of the form writes", column)
	case at < 0:
		return "", nil, fmt.Errorf("it sets the %s column, which the form has no field for: add one, such as a NewHidden", column)
	}
	input := inputs[at]
	if input.Password || input.CurrentPassword || input.Translatable || input.Items != nil || input.Upload != nil || input.Link != nil || input.RelatedValue != nil {
		return "", nil, fmt.Errorf("it sets the %s field: it sets no password, file, relationship, list of items or translatable field", column)
	}
	value, err := json.Marshal(s.value)
	if err != nil {
		return "", nil, fmt.Errorf("the value of the %s field: %w", column, err)
	}
	encoded := jsontext.Value(value)
	if input.Format != nil {
		if encoded, err = input.Format(encoded); err != nil {
			return "", nil, fmt.Errorf("the value of the %s field: %w", column, err)
		}
	}
	if input.Choice {
		if encoded, err = bind.OptionValue(encoded); err != nil {
			return "", nil, fmt.Errorf("the value of the %s field: %w", column, err)
		}
	}

	return column, encoded, nil
}

func (f *Form) bindSaveButtons(probe *bind.Probe, inputs []bind.Input) ([]bind.SaveButton, error) {
	if len(f.saveButtons) == 0 {
		return nil, nil
	}
	if !probe.AllowsSaveButtons() {
		return nil, errors.New("its SaveButtons save a record, which only the form of a resource or of a relation manager does: remove them")
	}
	buttons := make([]bind.SaveButton, 0, len(f.saveButtons))
	var problems []error
	for _, declared := range f.saveButtons {
		button, err := declared.bind(probe, inputs)
		if err == nil && slices.ContainsFunc(buttons, func(other bind.SaveButton) bool { return other.Schema.Name == declared.name }) {
			err = fmt.Errorf("two save buttons are named %s: give each a name of its own", declared.name)
		}
		if err != nil {
			problems = append(problems, declared.site.At(err))
		}
		buttons = append(buttons, button)
	}

	return buttons, errors.Join(problems...)
}
