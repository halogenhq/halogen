package oauth

import (
	"crypto/sha256"
	"crypto/subtle"
	"encoding/base64"
	"fmt"
	"net/url"
	"slices"
	"strings"

	"halogenhq.dev/halogen/ai"
)

// Parameters are the parameters of an authorization or a token request. OAuth
// refuses a parameter that is sent twice, and reads an empty one as absent.
type Parameters map[string]string

// ParseParameters returns the parameters that query encodes, a URL's query or
// a form's body.
func ParseParameters(query string) (Parameters, error) {
	values, err := url.ParseQuery(query)
	if err != nil {
		return nil, fmt.Errorf("the parameters are malformed")
	}
	parameters := Parameters{}
	for name, sent := range values {
		if len(sent) > 1 {
			return nil, fmt.Errorf("the `%s` parameter is repeated", name)
		}
		parameters[name] = sent[0]
	}

	return parameters, nil
}

// Authorization is an authorization request that was checked, and what its
// answer needs. The cache keeps it while the user reads the consent page.
type Authorization struct {
	// Client is the ID of the client's row.
	Client        string
	ClientID      string
	RedirectURI   string
	CodeChallenge string
	Grant         ai.Grant
	Resource      string
	State         string
}

// RedirectURI returns the request's redirect_uri, which must be one of the
// client's to the letter. Until it is, the request goes nowhere.
func (p Parameters) RedirectURI(client *Client) (string, error) {
	asked := p["redirect_uri"]
	if asked == "" {
		return "", fmt.Errorf("the request has no `redirect_uri`")
	}
	if !slices.Contains(client.RedirectURIs, asked) {
		return "", fmt.Errorf("the `redirect_uri` isn't one that the client registered")
	}

	return asked, nil
}

// Authorization checks the request for client (RFC 6749, section 4.1.1, with
// OAuth 2.1's PKCE and RFC 8707's resource). The client is told of its error
// at redirectURI.
func (p Parameters) Authorization(client *Client, redirectURI, resource string) (*Authorization, *Error) {
	challenge := p["code_challenge"]
	switch {
	case p["response_type"] != "code":
		return nil, &Error{"unsupported_response_type", "the server issues authorization codes alone"}
	case challenge == "":
		return nil, InvalidRequest("the request has no PKCE `code_challenge`")
	case p["code_challenge_method"] != "S256":
		return nil, InvalidRequest("the `code_challenge_method` must be `S256`")
	case !isPKCEValue(challenge):
		return nil, InvalidRequest("the `code_challenge` is malformed")
	case p["resource"] == "":
		return nil, InvalidTarget("the request has no `resource`")
	case !IsResource(p["resource"], resource):
		return nil, InvalidTarget("the `resource` isn't this panel's MCP server")
	}
	grant := ai.NewGrant(ai.ScopeRead)
	if scope := p["scope"]; scope != "" {
		parsed, err := ai.ParseGrant(scope)
		if err != nil || parsed.IsEmpty() {
			return nil, &Error{"invalid_scope", "the `scope` names a scope that the panel doesn't have"}
		}
		grant = parsed
	}

	return &Authorization{
		Client: client.ID, ClientID: client.ClientID, RedirectURI: redirectURI, CodeChallenge: challenge,
		Grant: grant, Resource: resource, State: p["state"],
	}, nil
}

// IsResource reports whether asked names resource, with or without a slash
// at its end.
func IsResource(asked, resource string) bool {
	return strings.TrimRight(asked, "/") == resource
}

// Answer returns the URL that sends the user back to the client with the
// parameters, pairs of a name and a value, then the request's state and the
// issuer (RFC 9207).
func Answer(redirectURI, state, issuer string, parameters ...string) string {
	if state != "" {
		parameters = append(parameters, "state", state)
	}
	parameters = append(parameters, "iss", issuer)
	var query strings.Builder
	for i := 0; i+1 < len(parameters); i += 2 {
		if i > 0 {
			query.WriteByte('&')
		}
		query.WriteString(parameters[i] + "=" + url.QueryEscape(parameters[i+1]))
	}
	separator := "?"
	if strings.Contains(redirectURI, "?") {
		separator = "&"
	}

	return redirectURI + separator + query.String()
}

// RFC 7636 allows 43 to 128 unreserved characters.
func isPKCEValue(value string) bool {
	return len(value) >= 43 && len(value) <= 128 && !strings.ContainsFunc(value, func(char rune) bool {
		return isNotAlphanumeric(char) && !strings.ContainsRune("-._~", char)
	})
}

func verifies(challenge, verifier string) bool {
	sum := sha256.Sum256([]byte(verifier))

	return isPKCEValue(verifier) &&
		subtle.ConstantTimeCompare([]byte(base64.RawURLEncoding.EncodeToString(sum[:])), []byte(challenge)) == 1
}
