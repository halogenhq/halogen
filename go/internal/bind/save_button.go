package bind

import (
	"context"
	"encoding/json/jsontext"
	"maps"
	"slices"

	"halogenhq.dev/halogen/schema"
)

// SaveButton is a button that saves a form with some of its fields set.
type SaveButton struct {
	// Schema holds the button's label as it is declared, and what it sets.
	Schema schema.SaveButton
	// Label, when set, reads the label in the language of the request on ctx.
	Label func(ctx context.Context) string
	// VisibleFor, when set, decides who the button is for.
	VisibleFor *Ability
}

// ResolveSaveButtons returns buttons as the request on ctx reads them,
// without those that it denies the user.
func ResolveSaveButtons(ctx context.Context, buttons []SaveButton) ([]schema.SaveButton, error) {
	var shown []schema.SaveButton
	for _, button := range buttons {
		if button.VisibleFor != nil {
			allowed, err := button.VisibleFor.Allows(ctx)
			if err != nil {
				return nil, err
			}
			if !allowed {
				continue
			}
		}
		if button.Label != nil {
			button.Schema.Label = button.Label(ctx)
		}
		shown = append(shown, button.Schema)
	}

	return shown, nil
}

// SaveButtons returns those of buttons whose every field the user may
// write.
func (a Access) SaveButtons(buttons []schema.SaveButton) []schema.SaveButton {
	return slices.DeleteFunc(slices.Clone(buttons), func(button schema.SaveButton) bool { return a.locksAny(button) })
}

func (a Access) locksAny(button schema.SaveButton) bool {
	return slices.ContainsFunc(slices.Collect(maps.Keys(button.Values)), a.IsLocked)
}

// Offers reports whether the page of operation offers the button to the
// user on ctx, whose access is a, over what its form submits.
func (b SaveButton) Offers(ctx context.Context, operation schema.Operation, access Access, submitted map[string]any) (bool, error) {
	if b.VisibleFor != nil {
		if allowed, err := b.VisibleFor.Allows(ctx); err != nil || !allowed {
			return false, err
		}
	}
	hidden, _, _ := Conditions{VisibleWhen: b.Schema.VisibleWhen, HiddenWhen: b.Schema.HiddenWhen}.state(submitted)

	return !hidden && !access.locksAny(b.Schema) && !slices.Contains(b.Schema.HiddenOn, operation), nil
}

// Place returns values with those that the button sets in place.
func (b SaveButton) Place(values map[string]jsontext.Value) map[string]jsontext.Value {
	placed := maps.Clone(values)
	if placed == nil {
		placed = map[string]jsontext.Value{}
	}
	maps.Copy(placed, b.Schema.Values)

	return placed
}
