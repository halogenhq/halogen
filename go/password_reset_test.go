package halogen

import (
	"context"
	"slices"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/registry"
)

type librarian struct{}

func (librarian) AuthIdentifier() string    { return "7" }
func (librarian) AuthPassword() string      { return "" }
func (librarian) AuthRememberToken() string { return "" }

type borrower struct{ librarian }

// Two panels of two user types may each have a user with the same key.
func TestAResetReachesThePanelsOfItsUserTypeThatKeepAccess(t *testing.T) {
	staffed := func(id string) *Panel[librarian] {
		return NewPanel(id, func() auth.Ability[librarian] { return func(context.Context, *librarian) error { return nil } })
	}
	lobby := staffed("lobby").engine
	catalog := NewPanel("catalog", func() auth.Ability[borrower] { return func(context.Context, *borrower) error { return nil } })
	panels := &registry.Panels{}
	for _, panel := range []*panel{
		lobby,
		staffed("desk").AccessTokens(ai.NewAccessTokens("tokens")).engine,
		staffed("stacks").AccessTokens(ai.NewAccessTokens("tokens")).engine,
		catalog.AccessTokens(ai.NewAccessTokens("borrower_tokens")).engine,
	} {
		if err := panels.Add(panel, "", panel.path); err != nil {
			t.Fatal(err)
		}
	}

	var reached []string
	for _, keeper := range lobby.accessKeepers(panels) {
		reached = append(reached, keeper.id)
	}
	if !slices.Equal(reached, []string{"desk", "stacks"}) {
		t.Errorf("the reset reaches %v", reached)
	}
}
