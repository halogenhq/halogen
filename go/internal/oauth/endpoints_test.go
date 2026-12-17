package oauth

import (
	"context"
	"net/url"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/ai"
)

// The refusals that come before the store is read, so the application has no database.
func endpoints(t *testing.T) *laraveltest.Client {
	t.Helper()
	e := &Endpoints{
		Server: New(ai.NewOAuthServer("halogen_oauth").DynamicClientRegistration()),
		Issuer: func(context.Context) string { return issuer },
		MCP:    func(context.Context) string { return mcpURL },
		ConsentOf: func(_ context.Context, resource string) (string, bool) {
			return mcpURL, resource == mcpURL
		},
	}

	return laraveltest.New(t, laravel.Options{Routes: laravel.Routes{Bare: func(route *routing.Router, _ *config.Config) {
		route.Post("/oauth/token", e.Token).Middleware(ReadForm)
		route.Post("/oauth/revoke", e.Revoke).Middleware(ReadForm)
		route.Post("/oauth/register", e.Register).Middleware(ReadMetadata)
	}}})
}

func assertRefuses(t *testing.T, res *webtest.Response, status int, code, description string) {
	t.Helper()
	res.AssertStatus(status).AssertHeader("Cache-Control", "no-store").
		AssertExactJSON(map[string]any{"error": code, "error_description": description})
}

func TestTheTokenEndpointsTakeAPublicClientsForm(t *testing.T) {
	client := endpoints(t)
	for _, path := range []string{"/oauth/token", "/oauth/revoke"} {
		assertRefuses(t, client.WithHeader("Authorization", "Basic Zm9yZ2U6c2ho").Post(path, url.Values{"client_id": {claudeURL}}),
			401, "invalid_client", "the server's clients are public and send no secret")
		assertRefuses(t, client.Post(path, url.Values{"client_id": {claudeURL}, "client_secret": {"shh"}}),
			401, "invalid_client", "the server's clients are public and send no secret")
		assertRefuses(t, client.Post(path, url.Values{"client_id": {claudeURL, claudeURL}}),
			400, "invalid_request", "the `client_id` parameter is repeated")
		assertRefuses(t, client.PostBody(path, "application/x-www-form-urlencoded", []byte("client_id=%zz")),
			400, "invalid_request", "the parameters are malformed")
		assertRefuses(t, client.Post(path, url.Values{"grant_type": {"refresh_token"}}),
			401, "invalid_client", "the request has no `client_id`")
	}
}

func TestARegistrationTakesOnlyWhatThePanelServes(t *testing.T) {
	client := endpoints(t)
	redirects := "a client registers one to ten redirect URIs, each HTTPS or HTTP on the loopback address, without a fragment"
	callback := []string{"http://127.0.0.1:7777/callback"}
	for _, refused := range []struct {
		body              any
		code, description string
	}{
		{map[string]any{}, "invalid_redirect_uri", redirects},
		{map[string]any{"redirect_uris": make([]string, 11)}, "invalid_redirect_uri", redirects},
		{map[string]any{"redirect_uris": []string{"http://example.com/callback"}}, "invalid_redirect_uri", redirects},
		{map[string]any{"redirect_uris": []string{"https://example.com/callback#top"}}, "invalid_redirect_uri", redirects},
		{map[string]any{"redirect_uris": []string{"javascript:alert(1)"}}, "invalid_redirect_uri", redirects},
		{map[string]any{"redirect_uris": []string{"forge://callback"}}, "invalid_redirect_uri", redirects},
		{map[string]any{"redirect_uris": callback, "token_endpoint_auth_method": "client_secret_basic"},
			"invalid_client_metadata", "every client is public: its `token_endpoint_auth_method` is `none`"},
		{map[string]any{"redirect_uris": callback, "grant_types": []string{"client_credentials"}},
			"invalid_client_metadata", "a client may use the authorization code and the refresh token alone"},
		{map[string]any{"redirect_uris": callback, "response_types": []string{"token"}},
			"invalid_client_metadata", "the server issues authorization codes alone"},
		{[]string{"https://example.com/callback"}, "invalid_client_metadata", "the body isn't a client's JSON metadata"},
	} {
		assertRefuses(t, client.PostJSON("/oauth/register", refused.body), 400, refused.code, refused.description)
	}
	assertRefuses(t, client.PostBody("/oauth/register", "application/json", []byte(`{"redirect_uris":`)),
		400, "invalid_client_metadata", "the body isn't a client's JSON metadata")
}

func TestARedirectURIIsHTTPSOrLoopback(t *testing.T) {
	for _, accepted := range []string{
		"https://claude.ai/api/mcp/auth_callback", "http://127.0.0.1/callback", "http://[::1]:8080/callback", "http://localhost:3000/cb?x=1",
	} {
		if !IsRedirectURI(accepted) {
			t.Errorf("%s is refused", accepted)
		}
	}
	for _, refused := range []string{
		"", "/callback", "https:///callback", "http://localhost.example.com/cb", "https://example.com/a b", "data:text/html,x",
		"javascript:alert(1)", "javascript://claude.ai/%0Aalert(1)", "https://claude.ai/cb#x",
	} {
		if IsRedirectURI(refused) {
			t.Errorf("%s registers", refused)
		}
	}
}

func TestOnlyAnHTTPSAddressIsShownOfAClient(t *testing.T) {
	if uri := httpsOnly("https://example.com/logo.png"); uri == nil || *uri != "https://example.com/logo.png" {
		t.Errorf("the logo is %v", uri)
	}
	for _, refused := range []string{"", "http://example.com/logo.png", "javascript:alert(1)", strings.Repeat(" ", 3)} {
		if uri := httpsOnly(refused); uri != nil {
			t.Errorf("%q is kept", refused)
		}
	}
}
