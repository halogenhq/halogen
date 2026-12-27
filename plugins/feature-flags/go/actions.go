package featureflags

import (
	"context"
	"fmt"
	"strconv"
	"strings"

	"go.laravel.com/feature"
	"go.laravel.com/lang"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// A switch stores the state that it switches to, or forgets what is stored for
// "".

// verb is what the heading of a switch's dialog says before the flag.
func verb(ctx context.Context, to State) string {
	switch to {
	case StateOn:
		return lang.Get(ctx, "Turn on")
	case StateOff:
		return lang.Get(ctx, "Turn off")
	}

	return lang.Get(ctx, "Forget")
}

func drawn[M, I any](d *action.Definition[M, I], to State) *action.Definition[M, I] {
	switch to {
	case StateOn:
		return d.Label("Turn on").PastLabel("Turned on").Icon(schema.IconToggleRight)
	case StateOff:
		return d.Label("Turn off").PastLabel("Turned off").Icon(schema.IconToggleLeft)
	}

	return d.Label("Forget").PastLabel("Forgotten").Icon(schema.IconEraser).Color(schema.ColorDanger).Destructive()
}

func isFor(ctx context.Context, to State, flag, holder string) string {
	switch to {
	case StateOn:
		return lang.Get(ctx, ":flag is on for :holder.", "flag", flag, "holder", holder)
	case StateOff:
		return lang.Get(ctx, ":flag is off for :holder.", "flag", flag, "holder", holder)
	}

	return lang.Get(ctx, "The value is forgotten.")
}

// PickedInput is the record to turn a flag on or off for.
type PickedInput struct {
	Holder string `json:"holder"`
}

// switchOne stores a value of the flag for the record that the user picks.
type switchOne[U User] struct {
	plugin *Plugin[U]
	to     State
}

// Definition shows the picker.
func (s switchOne[U]) Definition(d *action.Definition[Flag, PickedInput]) *action.Definition[Flag, PickedInput] {
	return drawn(d, s.to).
		Schema(func(in *PickedInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.Holder).Label("For").Required().SearchResultsFunc(s.plugin.search).OptionLabelsFunc(s.plugin.titles),
			}
		}).
		ModalHeadingFunc(func(ctx context.Context, flag *Flag) string { return verb(ctx, s.to) + " " + flag.Name }).
		ModalDescription("This stores a value, so the flag's rule isn't asked for them any more.").
		ModalSubmitActionLabel(map[State]string{StateOn: "Turn on", StateOff: "Turn off"}[s.to]).
		VisibleFunc(func(flag *Flag) bool { return flag.IsChangeable && flag.HasHolders })
}

// Authorize lets the users who change the flags change the flag.
func (switchOne[U]) Authorize(ctx context.Context, user *U, _ *Flag) error {
	return Manage[U]()(ctx, user)
}

// Handle stores the value, unless the flag isn't for the record's model.
func (s switchOne[U]) Handle(ctx context.Context, flag *Flag, _ *U, input PickedInput) (*action.Result, error) {
	holder, at, ok, err := s.plugin.picked(ctx, input.Holder)
	if err != nil {
		return nil, err
	}
	if !ok {
		return nil, refused(lang.Get(ctx, "Pick one from the list."))
	}
	definition, _ := feature.Find(ctx, flag.Name)
	if s.plugin.scopeAt(definition) != at {
		return nil, refused(lang.Get(ctx, "The flag is for: :scopes.", "scopes", strings.Join(flag.Scopes, ", ")))
	}
	before, err := stateFor(ctx, flag.Name, holder.stored)
	if err != nil {
		return nil, err
	}
	if err := holder.switchTo(ctx, definition, s.to); err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("value", holder.link.Title, before.logged(ctx), s.to.logged(ctx))); err != nil {
		return nil, err
	}

	return action.Success(isFor(ctx, s.to, flag.Name, holder.link.Title)), nil
}

func refused(message string) error {
	var invalid validation.Errors
	invalid.Add("holder", message)

	return &web.InputError{Fields: invalid}
}

// search returns the records that the user finds by a scope's column.
func (p *Plugin[U]) search(ctx context.Context, text string) ([]schema.SelectOption, error) {
	var options []schema.SelectOption
	for at, scope := range p.scopes {
		found, err := scope.search(ctx, text)
		if err != nil {
			return nil, err
		}
		for _, holder := range found {
			options = append(options, p.option(at, holder))
		}
	}

	return options[:min(len(options), mostFound)], nil
}

func (p *Plugin[U]) titles(ctx context.Context, values []string) ([]schema.SelectOption, error) {
	var options []schema.SelectOption
	for _, value := range values {
		holder, at, ok, err := p.picked(ctx, value)
		if err != nil {
			return nil, err
		}
		if ok {
			options = append(options, p.option(at, holder))
		}
	}

	return options, nil
}

func (p *Plugin[U]) option(at int, holder holder) schema.SelectOption {
	label := holder.link.Title
	// Several models can have a record of the same title.
	if len(p.scopes) > 1 {
		label = fmt.Sprintf("%s (%s)", label, holder.link.ModelLabel)
	}

	return schema.SelectOption{Value: strconv.Itoa(at) + "|" + holder.key, Label: label}
}

// TurnOnFor stores that the flag is on for the record that the user picks.
type TurnOnFor[U User] struct{ switchOne[U] }

// Definition labels the action, and fills its button.
func (t TurnOnFor[U]) Definition(d *action.Definition[Flag, PickedInput]) *action.Definition[Flag, PickedInput] {
	return t.switchOne.Definition(d).Label("Turn on for…").Color(schema.ColorPrimary)
}

// TurnOffFor stores that the flag is off for the record that the user picks.
type TurnOffFor[U User] struct{ switchOne[U] }

// Definition labels the action.
func (t TurnOffFor[U]) Definition(d *action.Definition[Flag, PickedInput]) *action.Definition[Flag, PickedInput] {
	return t.switchOne.Definition(d).Label("Turn off for…")
}

// switchStored changes every value that is stored of the flag, or forgets
// them. Laravel leaves whoever hasn't checked it to its rule.
type switchStored[U User] struct {
	plugin *Plugin[U]
	to     State
}

// Definition asks before the action runs.
func (s switchStored[U]) Definition(d *action.Definition[Flag, struct{}]) *action.Definition[Flag, struct{}] {
	return drawn(d, s.to).
		RequiresConfirmation().
		ModalHeadingFunc(func(ctx context.Context, flag *Flag) string { return verb(ctx, s.to) + " " + flag.Name }).
		ModalDescriptionFunc(func(ctx context.Context, flag *Flag) string {
			says := lang.Get(ctx, "Anyone who hasn't been checked yet still gets the flag's rule.")
			if s.to == "" {
				says = lang.Get(ctx, "The flag's rule decides again at the next check.")
			}
			if stored, ok := flag.stored(); ok {
				says = lang.Get(ctx, "Stored values: :count.", "count", stored) + " " + says
			}

			return says
		}).
		VisibleFunc(func(flag *Flag) bool {
			if !flag.IsChangeable || !flag.HasHolders {
				return false
			}
			stored, ok := flag.stored()
			switch {
			case !ok:
				return true
			case s.to == StateOn:
				return *flag.Off > 0
			case s.to == StateOff:
				return *flag.On > 0
			}

			return stored > 0
		})
}

// Authorize lets the users who change the flags change the flag.
func (switchStored[U]) Authorize(ctx context.Context, user *U, _ *Flag) error {
	return Manage[U]()(ctx, user)
}

// Handle changes the values.
func (s switchStored[U]) Handle(ctx context.Context, flag *Flag, _ *U, _ struct{}) (*action.Result, error) {
	definition, _ := feature.Find(ctx, flag.Name)
	if err := s.plugin.scopes[s.plugin.scopeAt(definition)].switchAll(ctx, definition, s.to); err != nil {
		return nil, err
	}
	if stored, ok := flag.stored(); ok {
		after := map[State]int{s.to: stored}
		if err := action.Changed(ctx, action.NewChange("on", "On", *flag.On, after[StateOn])); err != nil {
			return nil, err
		}
		if err := action.Changed(ctx, action.NewChange("off", "Off", *flag.Off, after[StateOff])); err != nil {
			return nil, err
		}
	}
	switch s.to {
	case StateOn:
		return action.Success(lang.Get(ctx, ":flag is on for all stored.", "flag", flag.Name)), nil
	case StateOff:
		return action.Success(lang.Get(ctx, ":flag is off for all stored.", "flag", flag.Name)), nil
	}

	return action.Success(lang.Get(ctx, "The values are forgotten.")), nil
}

// TurnOnStored turns every stored value of the flag on.
type TurnOnStored[U User] struct{ switchStored[U] }

// Definition labels the action.
func (t TurnOnStored[U]) Definition(d *action.Definition[Flag, struct{}]) *action.Definition[Flag, struct{}] {
	return t.switchStored.Definition(d).Label("Turn on for all stored")
}

// TurnOffStored turns every stored value of the flag off.
type TurnOffStored[U User] struct{ switchStored[U] }

// Definition labels the action.
func (t TurnOffStored[U]) Definition(d *action.Definition[Flag, struct{}]) *action.Definition[Flag, struct{}] {
	return t.switchStored.Definition(d).Label("Turn off for all stored")
}

// ForgetStored forgets every stored value of the flag.
type ForgetStored[U User] struct{ switchStored[U] }

// Definition labels the action.
func (f ForgetStored[U]) Definition(d *action.Definition[Flag, struct{}]) *action.Definition[Flag, struct{}] {
	return f.switchStored.Definition(d).Label("Forget for all stored")
}

// switchApplication stores a value of a flag for the whole application, or
// forgets it.
type switchApplication[U User] struct{ to State }

// Definition asks before the action runs.
func (s switchApplication[U]) Definition(d *action.Definition[Flag, struct{}]) *action.Definition[Flag, struct{}] {
	says := "This is for everyone who uses the application."
	if s.to == "" {
		says = "The flag's rule decides again at the next check."
	}

	return drawn(d, s.to).
		RequiresConfirmation().
		ModalHeadingFunc(func(ctx context.Context, flag *Flag) string { return verb(ctx, s.to) + " " + flag.Name }).
		ModalDescription(says).
		VisibleFunc(func(flag *Flag) bool {
			stored, ok := flag.stored()

			return flag.IsChangeable && !flag.HasHolders && flag.State != s.to && (s.to != "" || !ok || stored > 0)
		})
}

// Authorize lets the users who change the flags change the flag.
func (switchApplication[U]) Authorize(ctx context.Context, user *U, _ *Flag) error {
	return Manage[U]()(ctx, user)
}

// Handle stores the value.
func (s switchApplication[U]) Handle(ctx context.Context, flag *Flag, _ *U, _ struct{}) (*action.Result, error) {
	definition, _ := feature.Find(ctx, flag.Name)
	before, err := stateFor(ctx, flag.Name, application)
	if err != nil {
		return nil, err
	}
	if err := storeFor(ctx, feature.Global{}, definition, s.to); err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("value", "The whole application", before.logged(ctx), s.to.logged(ctx))); err != nil {
		return nil, err
	}
	switch s.to {
	case StateOn:
		return action.Success(lang.Get(ctx, ":flag is on.", "flag", flag.Name)), nil
	case StateOff:
		return action.Success(lang.Get(ctx, ":flag is off.", "flag", flag.Name)), nil
	}

	return action.Success(lang.Get(ctx, "The value is forgotten.")), nil
}

// TurnOn turns a flag of the whole application on.
type TurnOn[U User] struct{ switchApplication[U] }

// Definition fills the action's button.
func (t TurnOn[U]) Definition(d *action.Definition[Flag, struct{}]) *action.Definition[Flag, struct{}] {
	return t.switchApplication.Definition(d).Color(schema.ColorPrimary)
}

// TurnOff turns a flag of the whole application off.
type TurnOff[U User] struct{ switchApplication[U] }

// Forget forgets the value of a flag of the whole application.
type Forget[U User] struct{ switchApplication[U] }

// switchValue changes one stored value, or forgets it.
type switchValue[U User] struct {
	plugin *Plugin[U]
	to     State
}

// Definition asks before the action runs.
func (s switchValue[U]) Definition(d *action.Definition[StoredValue, struct{}]) *action.Definition[StoredValue, struct{}] {
	return drawn(d, s.to).
		RequiresConfirmation().
		ModalHeadingFunc(func(ctx context.Context, value *StoredValue) string { return verb(ctx, s.to) + " " + value.Flag }).
		ModalDescriptionFunc(func(ctx context.Context, value *StoredValue) string {
			if s.to == "" {
				return lang.Get(ctx, "For :holder, the flag's rule decides again at the next check.", "holder", value.Holder)
			}

			return lang.Get(ctx, "For :holder alone.", "holder", value.Holder)
		}).
		VisibleFunc(func(value *StoredValue) bool { return value.IsChangeable && value.State != s.to })
}

// Authorize lets the users who change the flags change the value.
func (switchValue[U]) Authorize(ctx context.Context, user *U, _ *StoredValue) error {
	return Manage[U]()(ctx, user)
}

// Handle changes the value, unless its record went in the meantime.
func (s switchValue[U]) Handle(ctx context.Context, value *StoredValue, _ *U, _ struct{}) (*action.Result, error) {
	definition, _ := feature.Find(ctx, value.Flag)
	var err error
	if value.Scope == application {
		err = storeFor(ctx, feature.Global{}, definition, s.to)
	} else {
		var named map[string]holder
		if named, err = s.plugin.named(ctx, []string{value.Scope}); err != nil {
			return nil, err
		}
		holder, ok := named[value.Scope]
		if !ok {
			return action.Danger(lang.Get(ctx, "The record is gone.")), nil
		}
		err = holder.switchTo(ctx, definition, s.to)
	}
	if err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("value", value.Flag, value.State.logged(ctx), s.to.logged(ctx))); err != nil {
		return nil, err
	}

	return action.Success(isFor(ctx, s.to, value.Flag, value.Holder)), nil
}

// TurnValueOn turns one stored value on.
type TurnValueOn[U User] struct{ switchValue[U] }

// TurnValueOff turns one stored value off.
type TurnValueOff[U User] struct{ switchValue[U] }

// ForgetValue forgets one stored value.
type ForgetValue[U User] struct{ switchValue[U] }
