package emailtexts

import (
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// State is which text of a language goes out.
type State string

// The states of a text.
const (
	// StateDefault is a language without a text of its own, where the next one
	// goes out, in the end the code's.
	StateDefault State = "default"
	// StateChanged is the team's.
	StateChanged State = "changed"
	// StateNeedsAttention is the default, since the team's text names a tag that
	// is gone, or lacks one that the email needs.
	StateNeedsAttention State = "needs_attention"
)

var (
	stateLabels = []i18n.ValueLabel{
		table.ValueLabel(StateDefault, "Default"),
		table.ValueLabel(StateChanged, "Changed"),
		table.ValueLabel(StateNeedsAttention, "Needs attention"),
	}
	stateColors = []schema.ValueColor{
		table.ValueColor(StateDefault, schema.ColorGray),
		table.ValueColor(StateChanged, schema.ColorInfo),
		table.ValueColor(StateNeedsAttention, schema.ColorDanger),
	}
)
