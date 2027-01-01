package halogen

import (
	"errors"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

var errUndeclaredReveal = errors.New("the action answered with values to reveal: set Reveals in its definition")

// flashRevealed gives the values that result reveals, if any, to the page that the run goes to, whose visit takes them
// out of the session.
func flashRevealed(r *web.Request, result *bind.Result) error {
	revealed := result.Revealed
	switch {
	case revealed == nil:
		return nil
	case len(revealed.Values) == 0:
		return errors.New("the action reveals no value: add one with RevealedValues.Value")
	case result.Leads == bind.LeadsExternal:
		return errors.New("an action can't reveal values and leave the panel, whose page shows them: open the address with OpenInNewTab")
	}
	shown := schema.RevealedValues{Title: revealed.Title, Values: make([]schema.RevealedValue, len(revealed.Values))}
	if revealed.Description != "" {
		shown.Description = &revealed.Description
	}
	for i, value := range revealed.Values {
		shown.Values[i] = schema.RevealedValue{Label: value.Label.Message(r), Value: value.Value}
	}
	inertia.Flash(r, "revealedValues", shown)

	return nil
}
