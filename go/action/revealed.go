package action

import (
	"context"
	"log/slog"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
)

// RevealedValues is the values that a run shows once, such as a key that it
// just made, which Reveal opens in a dialog with a button that copies each. It
// prints and logs without the values.
type RevealedValues struct {
	title, description i18n.Label
	values             []bind.RevealedValue
}

// NewRevealedValues returns the dialog titled title, which Value fills.
func NewRevealedValues[L i18n.Words](title L) *RevealedValues {
	return &RevealedValues{title: i18n.LabelOf(title)}
}

// Description sets the sentence under the title, in place of "Copy this now:
// it won't be shown again".
func (v *RevealedValues) Description[L i18n.Words](description L) *RevealedValues {
	v.description = i18n.LabelOf(description)

	return v
}

// Value adds value under label, such as "API key", after those before it.
func (v *RevealedValues) Value[L i18n.Words](label L, value string) *RevealedValues {
	v.values = append(v.values, bind.RevealedValue{Label: i18n.LabelOf(label), Value: value})

	return v
}

// String returns the type's name without the values.
func (v *RevealedValues) String() string { return "action.RevealedValues([redacted])" }

// GoString returns the type's name without the values.
func (v *RevealedValues) GoString() string { return v.String() }

// LogValue logs the type's name without the values.
func (v *RevealedValues) LogValue() slog.Value { return slog.StringValue(v.String()) }

// Reveal returns a run's result that shows values once, such as a key that the
// run just made, in a dialog over the page that the run leads to, with a button
// that copies each. Only an action whose Definition sets Reveals answers with
// them: the panel fails the run of any other with a 500, and one that leads
// outside the panel, where nothing shows them.
//
// The page's answer alone has the values. They go in no toast, notification,
// activity log or event, and a program can't run the action, which would lose
// them.
//
//	action.Reveal(action.NewRevealedValues("API key rotated").Value("API key", key))
func Reveal(values *RevealedValues) *Result {
	return &Result{revealed: values}
}

func (v *RevealedValues) bound(ctx context.Context) *bind.Revealed {
	if v == nil {
		return nil
	}

	return &bind.Revealed{Title: v.title.Message(ctx), Description: v.description.Message(ctx), Values: v.values}
}
