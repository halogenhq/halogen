package oauth

import "halogenhq.dev/halogen/ai"

const (
	// JWTBearer is the grant type by which a client presents an identity
	// provider's assertion (RFC 7523).
	JWTBearer = "urn:ietf:params:oauth:grant-type:jwt-bearer"
	// The profile of the assertion, an ID-JAG.
	idJAGProfile = "urn:ietf:params:oauth:grant-profile:id-jag"
)

// ProtectedResource is the metadata document of a URL of the panel's MCP
// server or of its HTTP API (RFC 9728).
type ProtectedResource struct {
	Resource               string     `json:"resource"`
	AuthorizationServers   []string   `json:"authorization_servers"`
	ScopesSupported        []ai.Scope `json:"scopes_supported"`
	BearerMethodsSupported []string   `json:"bearer_methods_supported"`
	ResourceName           string     `json:"resource_name"`
}

// ProtectedResourceMetadata returns the document of the server at resource,
// whose tokens issuers issue. Without one it takes personal access tokens
// alone.
func ProtectedResourceMetadata(resource, name string, issuers ...string) ProtectedResource {
	return ProtectedResource{
		Resource: resource, AuthorizationServers: append([]string{}, issuers...), ScopesSupported: ai.Scopes(),
		BearerMethodsSupported: []string{"header"}, ResourceName: name,
	}
}

// AuthorizationServer is the authorization server's metadata document
// (RFC 8414).
type AuthorizationServer struct {
	Issuer                                     string     `json:"issuer"`
	AuthorizationEndpoint                      string     `json:"authorization_endpoint"`
	TokenEndpoint                              string     `json:"token_endpoint"`
	RevocationEndpoint                         string     `json:"revocation_endpoint"`
	RegistrationEndpoint                       string     `json:"registration_endpoint,omitempty"`
	ScopesSupported                            []ai.Scope `json:"scopes_supported"`
	ResponseTypesSupported                     []string   `json:"response_types_supported"`
	ResponseModesSupported                     []string   `json:"response_modes_supported"`
	GrantTypesSupported                        []string   `json:"grant_types_supported"`
	CodeChallengeMethodsSupported              []string   `json:"code_challenge_methods_supported"`
	TokenEndpointAuthMethodsSupported          []string   `json:"token_endpoint_auth_methods_supported"`
	RevocationEndpointAuthMethodsSupported     []string   `json:"revocation_endpoint_auth_methods_supported"`
	ClientIDMetadataDocumentSupported          bool       `json:"client_id_metadata_document_supported"`
	AuthorizationResponseIssParameterSupported bool       `json:"authorization_response_iss_parameter_supported"`
	AuthorizationGrantProfilesSupported        []string   `json:"authorization_grant_profiles_supported,omitempty"`
}

// Metadata returns the document of the server whose identifier is issuer.
// enterprise is whether it takes an identity provider's assertions.
func (s *Server) Metadata(issuer string, enterprise bool) AuthorizationServer {
	document := AuthorizationServer{
		Issuer:                        issuer,
		AuthorizationEndpoint:         issuer + "/oauth/authorize",
		TokenEndpoint:                 issuer + "/oauth/token",
		RevocationEndpoint:            issuer + "/oauth/revoke",
		ScopesSupported:               ai.Scopes(),
		ResponseTypesSupported:        []string{"code"},
		ResponseModesSupported:        []string{"query"},
		GrantTypesSupported:           []string{"authorization_code", "refresh_token"},
		CodeChallengeMethodsSupported: []string{"S256"},
		// Every client is public.
		TokenEndpointAuthMethodsSupported:          []string{"none"},
		RevocationEndpointAuthMethodsSupported:     []string{"none"},
		ClientIDMetadataDocumentSupported:          true,
		AuthorizationResponseIssParameterSupported: true,
	}
	if s.Registration {
		document.RegistrationEndpoint = issuer + "/oauth/register"
	}
	if enterprise {
		document.GrantTypesSupported = append(document.GrantTypesSupported, JWTBearer)
		document.AuthorizationGrantProfilesSupported = []string{idJAGProfile}
	}

	return document
}
