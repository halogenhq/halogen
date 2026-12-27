package featureflags

import (
	"context"

	"go.laravel.com/lang"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// State is what the stored values of a flag say together, or one of them.
type State string

// The states of a flag, and StateOn, StateOff and StateOther of a value.
const (
	StateOn  State = "on"
	StateOff State = "off"
	// StateMixed is on for some and off for others.
	StateMixed State = "mixed"
	// StateUnchecked is of a flag that nobody has checked, so its rule hasn't
	// run.
	StateUnchecked State = "unchecked"
	// StateOther is of values that aren't on or off, such as the name of a
	// variant.
	StateOther State = "other"
	// StateUnknown is of a flag whose values the application's store doesn't
	// list.
	StateUnknown State = "unknown"
)

var (
	states     = []State{StateOn, StateOff, StateMixed, StateUnchecked, StateOther, StateUnknown}
	stateNames = map[State]string{
		StateOn:        "On",
		StateOff:       "Off",
		StateMixed:     "On for some",
		StateUnchecked: "Not checked yet",
		StateOther:     "Other",
		StateUnknown:   "Unknown",
	}
	stateColors = []schema.ValueColor{
		table.ValueColor(StateOn, schema.ColorSuccess),
		table.ValueColor(StateOff, schema.ColorGray),
		table.ValueColor(StateMixed, schema.ColorInfo),
		table.ValueColor(StateUnchecked, schema.ColorGray),
		table.ValueColor(StateOther, schema.ColorWarning),
		table.ValueColor(StateUnknown, schema.ColorGray),
	}
)

// Label names the state.
func (s State) Label() string { return stateNames[s] }

func stateLabels() []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, len(states))
	for i, state := range states {
		labels[i] = table.ValueLabel(state, state.Label())
	}

	return labels
}

// logged is how the activity log names the state, nil for no value.
func (s State) logged(ctx context.Context) any {
	if s == "" {
		return nil
	}

	return lang.Get(ctx, s.Label())
}

// stateOf reads a value as Laravel stores it.
func stateOf(value string) State {
	switch value {
	case "true":
		return StateOn
	case "false":
		return StateOff
	}

	return StateOther
}
