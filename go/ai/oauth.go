package ai

// OAuthServer is the panel's OAuth 2.1 authorization server, which a panel
// takes with OAuth. An AI client such as Claude sends a user to it, the user
// chooses on the consent page what the client may do as them, and the client
// gets a token that lasts an hour, with a refresh token that rotates at each
// use.
//
// Every client is public, sends PKCE with S256, and names the panel's MCP
// server as the resource of its tokens. A client's ID is the HTTPS URL of its
// Client ID Metadata Document, unless DynamicClientRegistration lets clients
// register.
type OAuthServer struct {
	prefix       string
	registration bool
}

// NewOAuthServer returns the server whose five tables' names start with
// prefix, such as "halogen_oauth": halogen_oauth_clients, _consents,
// _authorization_codes, _tokens and _identities. They keep a code's and a
// token's SHA-256 alone.
func NewOAuthServer(prefix string) *OAuthServer {
	return &OAuthServer{prefix: prefix}
}

// DynamicClientRegistration lets a client register itself at the panel's
// oauth/register (RFC 7591), for a client without a metadata document. Anyone
// may register, ten times a minute from an address.
func (s *OAuthServer) DynamicClientRegistration() *OAuthServer {
	s.registration = true

	return s
}

// HasDynamicClientRegistration reports whether clients may register
// themselves.
func (s *OAuthServer) HasDynamicClientRegistration() bool { return s.registration }

// TablePrefix returns what the names of the server's tables start with.
func (s *OAuthServer) TablePrefix() string { return s.prefix }
