package form

import (
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/schema"
)

// AIAccess is the user's AI access among a page's components, as the profile
// places it: the personal access tokens with which AI clients act as them,
// with New token and Revoke, and the AI clients that they connected. The page
// sends their state, which a panel without access tokens and an OAuth server
// has none of, so there it shows nothing. It writes nothing.
type AIAccess struct {
	placed[*AIAccess]
}

// NewAIAccess returns the user's AI access, where it stands among the page's
// components:
//
//	form.New(form.NewSection("Account").Schema(form.NewTextInput(&p.Name)), form.NewAIAccess())
func NewAIAccess() *AIAccess {
	a := &AIAccess{}
	a.self, a.site = a, callsite.Here()

	return a
}

func (a *AIAccess) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := a.visibility(probe, outer, "the AI access")

	return builtin(schema.BuiltinComponent{AIAccess: &schema.AIAccess{
		Visibility:  shown.schema(),
		ColumnOrder: a.columnOrder,
		ColumnSpan:  a.columnSpan,
		ColumnStart: a.columnStart,
	}}, nil, err)
}
