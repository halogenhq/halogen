package oauth

import (
	"net/url"
	"slices"
	"testing"
)

const (
	issuer = "https://forge.test/admin"
	mcpURL = "https://forge.test/admin/mcp"
	apiURL = "https://forge.test/admin/forge/api"
	// RFC 7636, appendix B.
	challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
	verifier  = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
	callback  = "https://claude.ai/callback"
)

var (
	claude = &Client{ID: "01K", ClientID: "https://claude.ai/client.json", RedirectURIs: []string{callback}}
	// The URLs at which the user may ask for a token.
	doors = []string{mcpURL, apiURL}
)

func asked(t *testing.T, changes ...string) Parameters {
	t.Helper()
	values := url.Values{
		"response_type": {"code"}, "client_id": {claude.ClientID}, "redirect_uri": {callback}, "code_challenge": {challenge},
		"code_challenge_method": {"S256"}, "resource": {mcpURL}, "state": {"xyz"},
	}
	for pair := range slices.Chunk(changes, 2) {
		values.Set(pair[0], pair[1])
	}
	parameters, err := ParseParameters(values.Encode())
	if err != nil {
		t.Fatal(err)
	}

	return parameters
}

func TestAnAuthorizationRequestAsksForReadUnlessItNamesScopes(t *testing.T) {
	for scope, want := range map[string]string{"": "read", "read:posts write:posts": "read:posts write:posts"} {
		pending, refusal := asked(t, "scope", scope).Authorization(claude, callback, doors)
		if refusal != nil || pending.Grant.String() != want || pending.State != "xyz" {
			t.Errorf("a request for %q asks for %v, %v", scope, pending, refusal)
		}
	}
	if pending, refusal := asked(t, "resource", mcpURL+"/").Authorization(claude, callback, doors); refusal != nil || pending.Resource != mcpURL {
		t.Errorf("the MCP server with a slash at its end is %v, %v", pending, refusal)
	}
}

func TestAnAuthorizationRequestIsForOneOfTheURLsThatTheUserReaches(t *testing.T) {
	if pending, refusal := asked(t, "resource", apiURL).Authorization(claude, callback, doors); refusal != nil || pending.Resource != apiURL {
		t.Errorf("a tenant's API is %v, %v", pending, refusal)
	}
	if _, refusal := asked(t, "resource", apiURL).Authorization(claude, callback, []string{mcpURL}); refusal == nil || refusal.Code != "invalid_target" {
		t.Errorf("the API of a tenant that the user doesn't work for is %v", refusal)
	}
}

func TestARepeatedParameterIsRefused(t *testing.T) {
	if _, err := ParseParameters("client_id=a&client_id=b"); err == nil {
		t.Error("a request with two client_ids passes")
	}
}

func TestARedirectURIMatchesToTheLetter(t *testing.T) {
	if found, err := asked(t).RedirectURI(claude); err != nil || found != callback {
		t.Errorf("the client's own redirect URI gives %q, %v", found, err)
	}
	for _, other := range []string{callback + "/", callback + "?x=1", "https://claude.ai/Callback", "https://evil.test/callback", ""} {
		if found, err := asked(t, "redirect_uri", other).RedirectURI(claude); err == nil {
			t.Errorf("%q passes as %q", other, found)
		}
	}
	if _, err := asked(t).RedirectURI(&Client{}); err == nil {
		t.Error("a client without redirect URIs gets one")
	}
}

func TestEachWrongParameterIsItsError(t *testing.T) {
	for _, refused := range [][3]string{
		{"response_type", "token", "unsupported_response_type"},
		{"response_type", "", "unsupported_response_type"},
		{"code_challenge_method", "plain", "invalid_request"},
		{"code_challenge_method", "", "invalid_request"},
		{"code_challenge", "", "invalid_request"},
		{"code_challenge", "short", "invalid_request"},
		{"resource", "", "invalid_target"},
		{"resource", "https://forge.test/other/mcp", "invalid_target"},
		{"resource", "https://forge.test/admin/anvil/api", "invalid_target"},
		{"scope", "offline_access", "invalid_scope"},
		{"scope", "read admin", "invalid_scope"},
	} {
		if _, refusal := asked(t, refused[0], refused[1]).Authorization(claude, callback, doors); refusal == nil || refusal.Code != refused[2] {
			t.Errorf("%s=%s is %v, not %s", refused[0], refused[1], refusal, refused[2])
		}
	}
}

func TestAVerifierAnswersItsChallengeAlone(t *testing.T) {
	if !verifies(challenge, verifier) {
		t.Error("the verifier of RFC 7636 doesn't answer its challenge")
	}
	for _, other := range []string{verifier[:len(verifier)-1] + "l", "short", "", challenge} {
		if verifies(challenge, other) {
			t.Errorf("%q answers the challenge", other)
		}
	}
}

func TestAnAnswerKeepsTheRedirectURIsOwnQueryAndNamesItsIssuer(t *testing.T) {
	for _, want := range []struct{ got, url string }{
		{Answer(callback, "x", issuer, "code", "a b"), callback + "?code=a+b&state=x&iss=https%3A%2F%2Fforge.test%2Fadmin"},
		{Answer("http://127.0.0.1:3000/?x=1", "", issuer, "error", "access_denied"), "http://127.0.0.1:3000/?x=1&error=access_denied&iss=https%3A%2F%2Fforge.test%2Fadmin"},
	} {
		if want.got != want.url {
			t.Errorf("the answer is %s, not %s", want.got, want.url)
		}
	}
}

func TestAnErrorAnswersWithItsStatus(t *testing.T) {
	for code, status := range map[string]int{"invalid_client": 401, "invalid_grant": 400, "temporarily_unavailable": 503, "server_error": 400} {
		if got := (&Error{Code: code}).Status(); got != status {
			t.Errorf("%s answers %d, not %d", code, got, status)
		}
	}
}
