package bind

import "context"

// Tags are what a tags input suggests, and who may add a tag that it
// doesn't.
type Tags struct {
	Suggested []string
	// WithoutNew is whether nobody adds other tags.
	WithoutNew bool
	// NewFor, when set, decides who does.
	NewFor *Ability
}

// TakesNew reports whether the user on ctx may add a tag that the input
// doesn't suggest.
func (t *Tags) TakesNew(ctx context.Context) (bool, error) {
	if t.NewFor != nil {
		return t.NewFor.Allows(ctx)
	}

	return !t.WithoutNew, nil
}
