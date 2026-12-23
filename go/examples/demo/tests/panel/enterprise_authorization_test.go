package panel

import (
	"maps"
	"net/http"
	"net/url"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/eventtest"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

// Enterprise-managed authorization, which The Forge doesn't place: its staff and freelancers sign in with their own
// passwords or GitHub, and no workforce identity provider decides which AI clients the newsroom may use. These tests
// turn it on from the environment, with a fixture identity provider whose JWK set the HTTP fake serves beside Claude's
// metadata document, and exchange its ID-JAGs for the seeded staff.

const (
	idpIssuer = "https://forge.okta.example"
	idpKeys   = "https://forge.okta.example/oauth2/v1/keys"
	claudeURL = "https://claude.ai/oauth/mcp-oauth-client-metadata"
	jwtBearer = "urn:ietf:params:oauth:grant-type:jwt-bearer"
)

// enterprise is the panel whose newsroom trusts an identity provider.
type enterprise struct {
	t    testing.TB
	app  *laraveltest.Client
	idp  *halogentest.FakeIdentityProvider
	http *httpclienttest.Fake
}

func managed(t testing.TB) *enterprise {
	t.Helper()

	return managedOf(t, bootstrap.Options())
}

func managedOf(t testing.TB, options laravel.Options) *enterprise {
	t.Helper()
	app := tests.NewOf(t, options, laraveltest.Env(map[string]string{
		// The host of the tests' requests, since an assertion is for the panel at APP_URL.
		"APP_URL":                    "http://example.com",
		"HALOGEN_MCP_IDP_ISSUER":     idpIssuer,
		"HALOGEN_MCP_IDP_JWKS_URI":   idpKeys,
		"HALOGEN_MCP_IDP_ALGORITHMS": "ES256",
	}))
	idp := halogentest.NewFakeIdentityProvider(t, idpIssuer, "forge-2026")
	fake := httpclienttest.New(app).
		Respond(idpKeys, httpclienttest.JSON(idp.JWKSet())).
		Respond(claudeURL, httpclienttest.JSON(map[string]any{
			"client_id":                  claudeURL,
			"client_name":                "Claude",
			"client_uri":                 "https://claude.ai",
			"redirect_uris":              []string{"https://claude.ai/api/mcp/auth_callback"},
			"grant_types":                []string{"authorization_code", "refresh_token", jwtBearer},
			"token_endpoint_auth_method": "none",
		})).
		PreventStrayRequests()

	return &enterprise{t, app, idp, fake}
}

// present sends Claude's ID-JAG for the subject sub, whose address is email, to the admin panel's token endpoint.
func (e *enterprise) present(jti, sub, email, scope string, changes ...map[string]any) *webtest.Response {
	e.t.Helper()

	return e.presentTo("admin", jti, sub, email, scope, changes...)
}

func (e *enterprise) presentTo(panel, jti, sub, email, scope string, changes ...map[string]any) *webtest.Response {
	e.t.Helper()
	now := date.Now(e.app.Context())
	claims := map[string]any{
		"jti": jti, "sub": sub, "email": email, "email_verified": true, "aud": "http://example.com/" + panel, "resource": "http://example.com/" + panel + "/mcp",
		"client_id": claudeURL, "exp": now.Add(5 * time.Minute).Unix(), "iat": now.Unix(), "scope": scope,
	}
	for _, change := range changes {
		maps.Copy(claims, change)
	}

	return e.app.NewBrowser().WithIP("10.0.4.1").Post("/"+panel+"/oauth/token", url.Values{
		"grant_type": {jwtBearer}, "client_id": {claudeURL}, "assertion": {e.idp.IDJAG(e.t, claims)},
	})
}

func (e *enterprise) users() int {
	e.t.Helper()
	count, err := model.Query[models.User]().Count(e.app.Context())
	if err != nil {
		e.t.Fatal(err)
	}

	return int(count)
}

func TestTheIdentityProvidersGrantFindsStaffByTheirVerifiedEmailThenBySubject(t *testing.T) {
	newsroom := managed(t)
	events := eventtest.New(newsroom.app)
	minh := tests.Staff(t, newsroom.app.Context(), models.RoleEditor)

	// The provider's scopes that the panel doesn't have drop out of the grant.
	newsroom.present("1", "00u-minh", minh.Email, "read write:posts openid").AssertOK().AssertJSONPath("scope", "read write:posts")
	connected := func(e ai.ClientAuthorized) bool {
		return e.Actor == minh.AuthIdentifier() && e.Client == claudeURL && e.Issuer == idpIssuer
	}
	halogentest.AssertSecurityEvent(t, events, connected)

	// The subject stays linked to Minh when the provider changes his address, and the keys and Claude's document are
	// read once.
	newsroom.present("2", "00u-minh", "minh.nguyen@forge.example", "read").AssertOK()
	for _, e := range events.Dispatched[ai.ClientAuthorized]() {
		if !connected(e) {
			t.Errorf("the assertion connected %+v", e)
		}
	}
	newsroom.app.AssertDatabaseCount("halogen_oauth_identities", 1)
	newsroom.http.AssertSentCount(2)
}

func TestASubjectThatMatchesNoVerifiedUserIsRefusedAndNeverCreated(t *testing.T) {
	newsroom := managed(t)
	events := eventtest.New(newsroom.app)
	unverified := tests.Hire(t, newsroom.app.Context(), models.RoleContributor, "unverified@forge.example")
	unverified.EmailVerifiedAt = nil
	if err := model.Save(newsroom.app.Context(), unverified); err != nil {
		t.Fatal(err)
	}
	users := newsroom.users()

	for jti, email := range map[string]string{"1": "stranger@forge.example", "2": unverified.Email} {
		newsroom.present(jti, "00u-"+jti, email, "read").AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "access_denied")
	}
	// A verified staff member's address, which the provider doesn't say it verified, may be anyone's.
	minh := tests.Staff(t, newsroom.app.Context(), models.RoleEditor)
	newsroom.present("3", "00u-3", minh.Email, "read", map[string]any{"email_verified": false}).
		AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "access_denied")
	if now := newsroom.users(); now != users {
		t.Errorf("the refused assertions left %d users, not %d", now, users)
	}
	halogentest.AssertSecurityEvent(t, events, func(e ai.GrantRefused) bool {
		return e.Panel == "/admin" && e.Issuer == idpIssuer && e.Client == claudeURL && e.IP == "10.0.4.1" && e.Reason == "the assertion's subject matches no user"
	})
	events.AssertNotDispatched[ai.ClientAuthorized]()
	newsroom.app.AssertDatabaseEmpty("halogen_oauth_tokens")
	newsroom.app.AssertDatabaseEmpty("halogen_oauth_identities")
}

func TestAnAssertionForAnotherPanelOrPresentedTwiceIsRefused(t *testing.T) {
	newsroom := managed(t)
	minh := tests.Staff(t, newsroom.app.Context(), models.RoleEditor)
	for name, change := range map[string]map[string]any{
		"another audience": {"aud": "http://example.com/write"},
		"another resource": {"resource": "http://example.com/write/mcp"},
		"another client":   {"client_id": "https://chatgpt.com/oauth/client.json"},
		"another issuer":   {"iss": "https://other.okta.example"},
	} {
		t.Run(name, func(t *testing.T) {
			if answer := newsroom.present(name, "00u-minh", minh.Email, "read", change); answer.Status != http.StatusBadRequest {
				t.Errorf("the assertion gets %d: %s", answer.Status, answer.Body)
			}
		})
	}

	newsroom.present("once", "00u-minh", minh.Email, "read").AssertOK()
	newsroom.present("once", "00u-minh", minh.Email, "read").AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "invalid_grant")
	newsroom.app.AssertDatabaseCount("halogen_oauth_tokens", 1)
}

// The application also answers on the subdomains of APP_URL's host, where another server may be a client of the same
// identity provider.
func TestAnAssertionIsForThePanelAtTheApplicationsURLWhateverTheRequestsHost(t *testing.T) {
	newsroom := managed(t)
	minh := tests.Staff(t, newsroom.app.Context(), models.RoleEditor)
	const other = "http://staging.example.com"
	at := func(jti string, changes map[string]any) *webtest.Response {
		now := date.Now(newsroom.app.Context())
		claims := map[string]any{
			"jti": jti, "sub": "00u-minh", "email": minh.Email, "email_verified": true, "aud": "http://example.com/admin",
			"client_id": claudeURL, "exp": now.Add(5 * time.Minute).Unix(), "iat": now.Unix(), "scope": "read write",
		}
		maps.Copy(claims, changes)

		return newsroom.app.NewBrowser().Post(other+"/admin/oauth/token", url.Values{
			"grant_type": {jwtBearer}, "client_id": {claudeURL}, "assertion": {newsroom.idp.IDJAG(t, claims)},
		})
	}

	at("1", map[string]any{"aud": other + "/admin", "resource": other + "/admin/mcp"}).
		AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "invalid_grant")
	at("2", map[string]any{"resource": other + "/admin/mcp"}).AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "invalid_grant")
	newsroom.app.AssertDatabaseEmpty("halogen_oauth_tokens")

	// The panel's own assertion works there, for the panel's own server.
	issued := at("3", nil).AssertOK().JSON[map[string]any]()
	callMCP(t, newsroom.app, "admin", "/admin/forge/mcp", issued["access_token"].(string)).AssertOK()

	// Its metadata offers the grant only where an assertion for that very server works.
	const metadata, grants = "/.well-known/oauth-authorization-server/admin", "grant_types_supported"
	newsroom.app.NewBrowser().Get("http://example.com"+metadata).AssertJSONPath("issuer", "http://example.com/admin").
		AssertJSONPath(grants, []any{"authorization_code", "refresh_token", jwtBearer})
	newsroom.app.NewBrowser().Get(other+metadata).AssertJSONPath("issuer", other+"/admin").
		AssertJSONPath(grants, []any{"authorization_code", "refresh_token"})
}

func TestAPanelGivesAnAssertionOfSomeoneWhomItDeniesNoToken(t *testing.T) {
	newsroom := managedOf(t, withDesk())
	events := eventtest.New(newsroom.app)
	ctx := newsroom.app.Context()
	author, editor := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleEditor)

	newsroom.presentTo("desk", "1", "00u-author", author.Email, "read").AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "access_denied")
	halogentest.AssertSecurityEvent(t, events, func(e ai.GrantRefused) bool {
		return e.Panel == "/desk" && e.Reason == "the panel denies the assertion's user"
	})
	newsroom.app.AssertDatabaseEmpty("halogen_oauth_tokens")
	newsroom.presentTo("desk", "2", "00u-minh", editor.Email, "read").AssertOK()
}

func TestClaudesFirstIDJAGConnectsItUntilMinhRevokesIt(t *testing.T) {
	newsroom := managed(t)
	minh := tests.Staff(t, newsroom.app.Context(), models.RoleEditor)
	newsroom.app.AssertDatabaseEmpty("halogen_oauth_clients")

	// Claude has never been to the consent page: the token endpoint reads its metadata document. It gets no refresh
	// token, since it asks the identity provider again instead.
	tokens := newsroom.present("1", "00u-minh", minh.Email, "read write:posts").AssertOK().
		AssertHeader("Cache-Control", "no-store").
		AssertJSONPath("token_type", "Bearer").
		AssertJSONPath("scope", "read write:posts")
	issued := tokens.JSON[map[string]any]()
	if _, has := issued["refresh_token"]; has {
		t.Error("the grant comes with a refresh token")
	}
	list := func() *halogentest.MCPResponse {
		return callMCP(t, newsroom.app, "admin", "/admin/forge/mcp", issued["access_token"].(string))
	}
	list().AssertOK()

	// Minh's profile lists the connection, marked with the identity provider, and Revoke stops it.
	browser := tests.As(t, newsroom.app, models.RoleEditor).WithoutRedirects()
	access := halogentest.ReadAIAccess(t, browser.Get("/admin/forge/profile").AssertOK())
	if len(access.Clients) != 1 || access.Clients[0].Name != "Claude" || access.Clients[0].Servers[0].Issuer == nil || *access.Clients[0].Servers[0].Issuer != idpIssuer {
		t.Fatalf("the profile lists %+v", access.Clients)
	}
	browser.From("/admin/forge/profile").Delete(*access.ClientsURL + "/" + access.Clients[0].ID).AssertRedirectBack()
	list().AssertUnauthorized().AssertHeaderContains("WWW-Authenticate", `error="invalid_token"`)
}

func TestATokenEndpointWithoutAnIdentityProviderTakesNoAssertion(t *testing.T) {
	client := tests.New(t)
	registered := client.NewBrowser().PostJSON("/admin/oauth/register", map[string]any{"client_name": "Claude", "redirect_uris": []string{"http://127.0.0.1:3000/callback"}}).
		AssertStatus(http.StatusCreated).JSON[map[string]any]()

	client.NewBrowser().Post("/admin/oauth/token", url.Values{
		"grant_type": {jwtBearer}, "client_id": {registered["client_id"].(string)}, "assertion": {strings.Repeat("a.", 2) + "a"},
	}).AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "unsupported_grant_type")

	// Nor does it read the metadata document of a client that it doesn't know, for anyone who asks.
	fake := httpclienttest.New(client).Respond(claudeURL, httpclienttest.JSON(map[string]any{
		"client_id": claudeURL, "client_name": "Claude", "redirect_uris": []string{"https://claude.ai/api/mcp/auth_callback"},
		"token_endpoint_auth_method": "none",
	})).PreventStrayRequests()
	client.NewBrowser().Post("/admin/oauth/token", url.Values{
		"grant_type": {jwtBearer}, "client_id": {claudeURL}, "assertion": {strings.Repeat("a.", 2) + "a"},
	}).AssertUnauthorized().AssertJSONPath("error", "invalid_client")
	fake.AssertNothingSent()
	client.AssertDatabaseMissing("halogen_oauth_clients", map[string]any{"client_id": claudeURL})
}
