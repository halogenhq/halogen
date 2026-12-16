package halogentest

import (
	"cmp"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

// AIEvent is an event of a panel's AI access that AssertSecurityEvent checks
// with Laravel's fake.
type AIEvent interface {
	ai.AccessTokenCreated | ai.AccessTokenRevoked | ai.ClientAuthorized | ai.ClientRevoked | ai.ScopeElevated | ai.GrantRefused
}

// CreateAccessToken creates a personal access token of user in the panel
// whose ID is panel, as New token on their profile would, without its
// confirmation, and returns its plain text, which a request sends as its
// bearer token:
//
//	token := halogentest.CreateAccessToken(t, client, "admin", &editor, ai.NewAccessToken{
//		Grant: ai.NewGrant(ai.ScopeRead).Only("posts"),
//	})
//	client.WithToken(token).PostJSON("/admin/mcp", message)
//
// The token is named Test token and holds read over every resource for the
// panel's longest lifetime, unless token says otherwise.
func CreateAccessToken(t testing.TB, client *laraveltest.Client, panel string, user auth.Authenticatable, token ai.NewAccessToken) string {
	t.Helper()
	token.Name = cmp.Or(token.Name, "Test token")
	if token.Grant.IsEmpty() {
		token.Grant = ai.NewGrant(ai.ScopeRead)
	}
	created, err := testhook.CreateAccessToken(client.Context(), panel, user.AuthIdentifier(), token)
	if err != nil {
		t.Fatalf("halogentest: the access token: %v", err)
	}

	return created.PlainText()
}

// ReadAIAccess returns the AI access that the page of response shows, a page
// whose form places form.NewAIAccess or a user's View page, once it passes
// the contract. It fails t when the page shows none.
func ReadAIAccess(t testing.TB, response *webtest.Response) schema.AIAccessState {
	t.Helper()
	page := readCheckedPage(t, response)
	var access schema.Nullable[schema.AIAccessState]
	switch schema.PageComponent(page.Component) {
	case schema.PageComponentPagesShow:
		access = ReadPage[schema.PagesShowProps](t, response).AIAccess
	case schema.PageComponentResourcesView:
		access = ReadPage[schema.ResourcesViewProps](t, response).AIAccess
	}
	state, ok := access.Value()
	if !ok {
		t.Fatalf("halogentest: the page %s shows no AI access", page.Component)
	}

	return state
}
