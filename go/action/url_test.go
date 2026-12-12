package action

import (
	"context"
	"reflect"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
)

// clip is a fixture of a URL action that some users may not follow.
type clip struct {
	ID  int64  `json:"id"`
	URL string `json:"url"`
}

type editor struct{ canEdit bool }

func (editor) AuthIdentifier() string    { return "" }
func (editor) AuthPassword() string      { return "" }
func (editor) AuthRememberToken() string { return "" }

func TestAURLActionShowsToTheUsersWhomItsAbilityAllows(t *testing.T) {
	edits := func() auth.Ability[editor] {
		return func(_ context.Context, user *editor) error { return auth.Allow(user.canEdit) }
	}
	item, err := NewURLAction[clip]("Open clip").
		URLFunc(func(_ context.Context, c *clip) (string, error) { return c.URL, nil }).
		VisibleFor(edits).
		BindAction(bind.ActionTarget{Model: reflect.TypeFor[clip]()})
	if err != nil {
		t.Fatal(err)
	}
	record := &clip{ID: 1, URL: "https://example.com/clip"}
	if err := item.Action.Authorize(auth.WithUser(t.Context(), &editor{canEdit: true}), record); err != nil {
		t.Errorf("an editor doesn't see the action: %v", err)
	}
	if err := item.Action.Authorize(auth.WithUser(t.Context(), &editor{}), record); err == nil {
		t.Error("a user whom the ability denies sees the action")
	}
}
