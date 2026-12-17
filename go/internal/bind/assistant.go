package bind

import (
	"context"
	"reflect"

	"halogenhq.dev/halogen/i18n"
)

// Assistant is the settings of a panel's assistant.
type Assistant struct {
	// VisibleFor allows the users who open it, everyone when nil, and User is
	// the type of the users whom its ability takes.
	VisibleFor func(ctx context.Context) error
	User       reflect.Type
	// Description is the line under an empty conversation's heading.
	Description *i18n.Label
	// Suggestions are the questions that an empty conversation offers.
	Suggestions []i18n.Label
	// KeyBindings are the shortcuts that open it.
	KeyBindings []string
}
