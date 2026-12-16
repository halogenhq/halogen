package halogentest

import (
	"cmp"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"encoding/json/v2"
	"maps"
	"testing"

	jose "github.com/go-jose/go-jose/v4"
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

// FakeIdentityProvider is an organization's identity provider for the tests
// of enterprise-managed authorization. It signs ID-JAGs with an ES256 key
// that it generates, and gives its JWK set, which a test serves at the URI
// that the panel trusts:
//
//	idp := halogentest.NewFakeIdentityProvider(t, "https://acme.okta.example", "acme-2026")
//	httpclienttest.New(client).Respond(keysURI, httpclienttest.JSON(idp.JWKSet())).PreventStrayRequests()
//	assertion := idp.IDJAG(map[string]any{"sub": "00u-minh", "email": minh.Email})
type FakeIdentityProvider struct {
	t      testing.TB
	issuer string
	key    jose.JSONWebKey
}

// NewFakeIdentityProvider returns the identity provider issuer, whose key has
// the ID kid in its JWK set.
func NewFakeIdentityProvider(t testing.TB, issuer, kid string) *FakeIdentityProvider {
	t.Helper()
	key, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}

	return &FakeIdentityProvider{t: t, issuer: issuer, key: jose.JSONWebKey{Key: key, KeyID: kid, Algorithm: string(jose.ES256), Use: "sig"}}
}

// JWKSet returns the JWK set of the provider's public key.
func (p *FakeIdentityProvider) JWKSet() jose.JSONWebKeySet {
	return jose.JSONWebKeySet{Keys: []jose.JSONWebKey{p.key.Public()}}
}

// IDJAG returns an ID-JAG of claims, such as jti, sub, email, aud, resource,
// client_id, exp, iat and scope, signed by the provider. Its iss is the
// provider's unless claims gives one.
func (p *FakeIdentityProvider) IDJAG(claims map[string]any) string {
	p.t.Helper()
	signed := map[string]any{"iss": p.issuer}
	maps.Copy(signed, claims)
	payload, err := json.Marshal(signed)
	if err != nil {
		p.t.Fatal(err)
	}
	options := (&jose.SignerOptions{}).WithType("oauth-id-jag+jwt").WithHeader("kid", p.key.KeyID)
	signer, err := jose.NewSigner(jose.SigningKey{Algorithm: jose.ES256, Key: p.key.Key}, options)
	if err != nil {
		p.t.Fatal(err)
	}
	signature, err := signer.Sign(payload)
	if err != nil {
		p.t.Fatal(err)
	}
	assertion, err := signature.CompactSerialize()
	if err != nil {
		p.t.Fatal(err)
	}

	return assertion
}
