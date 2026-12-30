package oauth

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	jose "github.com/go-jose/go-jose/v4"
	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/date"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/credentials"
)

// Enterprise-managed authorization, MCP's extension io.modelcontextprotocol/enterprise-managed-authorization: a client
// presents an assertion of the organization's identity provider, an ID-JAG (draft-ietf-oauth-identity-assertion-authz-
// grant), and gets an access token without the consent page.

const (
	idJAGType = "oauth-id-jag+jwt"

	leeway               = time.Minute
	maxAssertionLifetime = time.Hour

	maxJWKSBytes = 64 << 10

	// A new key goes through, and a forged kid can't hammer the provider.
	jwksRefresh = time.Minute

	maxLoggedIssuer = 255
)

// IdentityProvider is the one that the deploy trusts, from its environment.
type IdentityProvider struct {
	Issuer     string
	JWKSURI    string
	Algorithms []jose.SignatureAlgorithm
	// Tenant is the tenant of a multi-tenant issuer whose users the panel
	// serves, and empty for any.
	Tenant string
}

// None nor a shared secret is one of them.
var asymmetric = []jose.SignatureAlgorithm{
	jose.RS256, jose.RS384, jose.RS512, jose.PS256, jose.PS384, jose.PS512,
	jose.ES256, jose.ES384, jose.ES512, jose.EdDSA,
}

// ReadIdentityProvider returns the provider that HALOGEN_MCP_IDP_ISSUER,
// HALOGEN_MCP_IDP_JWKS_URI, HALOGEN_MCP_IDP_ALGORITHMS and
// HALOGEN_MCP_IDP_TENANT name, or nil without an issuer, which leaves the
// grant off.
func ReadIdentityProvider(env *config.Env) (*IdentityProvider, error) {
	provider := &IdentityProvider{
		Issuer:  strings.TrimSpace(env.String("HALOGEN_MCP_IDP_ISSUER")),
		JWKSURI: strings.TrimSpace(env.String("HALOGEN_MCP_IDP_JWKS_URI")),
		Tenant:  strings.TrimSpace(env.String("HALOGEN_MCP_IDP_TENANT")),
	}
	if provider.Issuer == "" {
		return nil, nil
	}
	if provider.JWKSURI == "" {
		return nil, errors.New("HALOGEN_MCP_IDP_ISSUER names an identity provider without its keys: set HALOGEN_MCP_IDP_JWKS_URI")
	}
	for _, name := range env.List("HALOGEN_MCP_IDP_ALGORITHMS") {
		algorithm := jose.SignatureAlgorithm(strings.TrimSpace(name))
		if !slices.Contains(asymmetric, algorithm) {
			return nil, fmt.Errorf("HALOGEN_MCP_IDP_ALGORITHMS names %q, which isn't an asymmetric algorithm such as RS256 or ES256", algorithm)
		}
		provider.Algorithms = append(provider.Algorithms, algorithm)
	}
	if provider.Algorithms == nil {
		provider.Algorithms = []jose.SignatureAlgorithm{jose.RS256, jose.ES256}
	}

	return provider, nil
}

// AssertionRequest is a token request with the grant type JWTBearer.
type AssertionRequest struct {
	// Assertion is the ID-JAG.
	Assertion string
	// ClientID is the client at the token endpoint.
	ClientID string
	// Issuer is the panel's authorization server, the assertion's audience.
	Issuer string
	// Resource is the panel's MCP server at the panel's own URL.
	Resource string
}

// Assertion is an ID-JAG that passed every check.
type Assertion struct {
	Identity
	// Email is the user's address, when the provider asserts that it
	// verified it, and empty otherwise.
	Email     string
	Grant     ai.Grant
	ExpiresAt time.Time
}

// Accept checks request's assertion, whose jti it accepts once. The error is
// an *Error for one that it refuses, such as while provider is nil.
func (p *IdentityProvider) Accept(ctx context.Context, request AssertionRequest) (*Assertion, error) {
	if p == nil {
		return nil, &Error{"unsupported_grant_type", "enterprise-managed authorization is off"}
	}
	signed, err := p.parse(request.Assertion)
	if err != nil {
		return nil, err
	}
	header := signed.Signatures[0].Protected
	keys, err := p.keys(ctx, false)
	if err != nil {
		return nil, err
	}
	if len(candidates(keys, header)) == 0 {
		if keys, err = p.keys(ctx, true); err != nil {
			return nil, err
		}
	}
	at := date.Now(ctx)
	assertion, jti, err := p.verify(signed, candidates(keys, header), request, at)
	if err != nil {
		return nil, err
	}
	// Last, so that an assertion which fails another check doesn't use up its jti.
	key := "halogen.mcp.id_jag:" + credentials.Hash(assertion.Issuer+"\n"+jti)
	first, err := cache.Add(ctx, key, true, max(assertion.ExpiresAt.Sub(at)+leeway, time.Second))
	if err != nil {
		return nil, err
	}
	if !first {
		return nil, invalidGrant("the assertion was already used")
	}

	return assertion, nil
}

func (p *IdentityProvider) parse(assertion string) (*jose.JSONWebSignature, error) {
	signed, err := jose.ParseSignedCompact(assertion, p.Algorithms)
	if _, unexpected := errors.AsType[*jose.ErrUnexpectedSignatureAlgorithm](err); unexpected {
		return nil, invalidGrant("the assertion's algorithm isn't one that the issuer is allowed")
	}
	if err != nil || len(signed.Signatures) != 1 {
		return nil, invalidGrant("the assertion isn't a JWT")
	}
	// RFC 7515 lets typ leave out application/, and compares it without case.
	kind, _ := signed.Signatures[0].Protected.ExtraHeaders[jose.HeaderType].(string)
	if strings.TrimPrefix(strings.ToLower(kind), "application/") != idJAGType {
		return nil, invalidGrant("the assertion's typ isn't " + idJAGType)
	}

	return signed, nil
}

type jwk struct {
	jose.JSONWebKey
	operations []string
}

// A key of a kind that the library doesn't know is left out, rather than the set with it.
func parseJWKS(body []byte) ([]jwk, error) {
	var set struct {
		Keys *[]jsontext.Value `json:"keys"`
	}
	if err := json.Unmarshal(body, &set); err != nil || set.Keys == nil {
		return nil, errors.New("HALOGEN_MCP_IDP_JWKS_URI doesn't serve a JWK set")
	}
	var keys []jwk
	for _, raw := range *set.Keys {
		var key jwk
		var operations struct {
			KeyOps []string `json:"key_ops"`
		}
		if key.UnmarshalJSON(raw) != nil || !key.Valid() || !key.IsPublic() || json.Unmarshal(raw, &operations) != nil {
			continue
		}
		key.operations = operations.KeyOps
		keys = append(keys, key)
	}

	return keys, nil
}

func (p *IdentityProvider) keys(ctx context.Context, refresh bool) ([]jwk, error) {
	hashed := credentials.Hash(p.JWKSURI)
	key := "halogen.mcp.jwks:" + hashed
	cached, ok, err := cache.Get[jsontext.Value](ctx, key)
	if err != nil {
		return nil, err
	}
	if ok {
		if refresh {
			if refresh, err = cache.Add(ctx, "halogen.mcp.jwks.refreshed:"+hashed, true, jwksRefresh); err != nil {
				return nil, err
			}
		}
		if !refresh {
			return parseJWKS(cached)
		}
	}
	document, err := fetch(ctx, p.JWKSURI, maxJWKSBytes)
	if unavailable, ok := errors.AsType[*unavailableFetch](err); ok {
		laravel.Report(ctx, err)
		return nil, &Error{"temporarily_unavailable", "the identity provider's keys can't be fetched: " + unavailable.reason}
	}
	if err != nil {
		return nil, fmt.Errorf("HALOGEN_MCP_IDP_JWKS_URI doesn't serve a JWK set: %w", err)
	}
	keys, err := parseJWKS(document.body)
	if err != nil {
		return nil, err
	}

	return keys, cache.Put(ctx, key, document.body, document.fresh)
}

// The keys that may verify the assertion: the one that its kid names, or each of the set's without a kid.
func candidates(keys []jwk, header jose.Header) []jwk {
	return slices.DeleteFunc(slices.Clone(keys), func(key jwk) bool {
		return header.KeyID != "" && key.KeyID != header.KeyID ||
			key.Use != "" && key.Use != "sig" ||
			key.operations != nil && !slices.Contains(key.operations, "verify") ||
			key.Algorithm != "" && key.Algorithm != header.Algorithm
	})
}

// A claim that is one string, or a list of one.
type single string

func (s *single) UnmarshalJSONFrom(decoder *jsontext.Decoder) error {
	if decoder.PeekKind() != '[' {
		return json.UnmarshalDecode(decoder, (*string)(s))
	}
	var values []string
	if err := json.UnmarshalDecode(decoder, &values); err != nil {
		return err
	}
	if len(values) == 1 {
		*s = single(values[0])
	}

	return nil
}

type claims struct {
	Issuer    *string `json:"iss"`
	Subject   *string `json:"sub"`
	Audience  *single `json:"aud"`
	ClientID  *string `json:"client_id"`
	ID        *string `json:"jti"`
	ExpiresAt *int64  `json:"exp"`
	IssuedAt  *int64  `json:"iat"`
	NotBefore *int64  `json:"nbf"`
	Resource  *single `json:"resource"`
	Scope     *string `json:"scope"`
	Tenant    string  `json:"tenant"`
	Email     string  `json:"email"`
	// An address that the provider didn't verify may belong to anyone, so it links no account.
	EmailVerified any `json:"email_verified"`
}

// Every check of the draft's section 4.4.1 but the jti's single use.
func (p *IdentityProvider) verify(signed *jose.JSONWebSignature, keys []jwk, request AssertionRequest, at time.Time) (*Assertion, string, error) {
	var payload []byte
	for _, key := range keys {
		if verified, err := signed.Verify(key.Key); err == nil {
			payload = verified
			break
		}
	}
	if payload == nil {
		return nil, "", invalidGrant("no key of the issuer's verifies the assertion")
	}
	var claims claims
	if json.Unmarshal(payload, &claims) != nil || claims.Issuer == nil || claims.Subject == nil || claims.Audience == nil ||
		claims.ClientID == nil || claims.ID == nil || claims.ExpiresAt == nil || claims.IssuedAt == nil {
		return nil, "", invalidGrant("the assertion's claims are malformed")
	}
	expiresAt, latest := time.Unix(*claims.ExpiresAt, 0), at.Add(leeway)
	switch {
	case *claims.Issuer != p.Issuer:
		return nil, "", invalidGrant("the assertion's issuer isn't the trusted one")
	case string(*claims.Audience) != request.Issuer:
		return nil, "", invalidGrant("the assertion's audience isn't this authorization server alone")
	case p.Tenant != "" && claims.Tenant != p.Tenant:
		return nil, "", invalidGrant("the assertion's tenant isn't the trusted one")
	case *claims.ClientID != request.ClientID:
		return nil, "", invalidGrant("the assertion is for another client")
	case !expiresAt.Add(leeway).After(at):
		return nil, "", invalidGrant("the assertion expired")
	case expiresAt.After(latest.Add(maxAssertionLifetime)):
		return nil, "", invalidGrant("the assertion is valid for longer than an hour")
	case time.Unix(*claims.IssuedAt, 0).After(latest) || claims.NotBefore != nil && time.Unix(*claims.NotBefore, 0).After(latest):
		return nil, "", invalidGrant("the assertion isn't valid yet")
	case *claims.ID == "" || *claims.Subject == "":
		return nil, "", invalidGrant("the assertion has no jti or no subject")
	case claims.Resource != nil && string(*claims.Resource) != request.Resource:
		return nil, "", invalidGrant("the assertion is for another resource")
	}
	grant, err := assertedGrant(claims.Scope)
	if err != nil {
		return nil, "", err
	}

	assertion := &Assertion{
		Identity: Identity{Issuer: *claims.Issuer, Tenant: claims.Tenant, Subject: *claims.Subject},
		Grant:    grant, ExpiresAt: expiresAt,
	}
	if claims.EmailVerified == true {
		assertion.Email = claims.Email
	}

	return assertion, *claims.ID, nil
}

// The provider's other scopes are dropped.
func assertedGrant(scope *string) (ai.Grant, error) {
	if scope == nil {
		return ai.NewGrant(ai.ScopeRead), nil
	}
	var scopes []ai.ResourceScope
	for text := range strings.SplitSeq(*scope, " ") {
		if known, err := ai.ParseResourceScope(text); err == nil {
			scopes = append(scopes, known)
		}
	}
	if len(scopes) == 0 {
		return ai.Grant{}, &Error{"invalid_scope", "none of the assertion's scopes is one of the panel's"}
	}

	return ai.GrantOf(scopes...), nil
}

// NamedIssuer returns the issuer that assertion names, unverified, for the
// event of its refusal alone.
func NamedIssuer(assertion string) string {
	signed, err := jose.ParseSignedCompact(assertion, append([]jose.SignatureAlgorithm{jose.HS256, jose.HS384, jose.HS512}, asymmetric...))
	if err != nil {
		return ""
	}
	var named struct {
		Issuer string `json:"iss"`
	}
	if json.Unmarshal(signed.UnsafePayloadWithoutVerification(), &named) != nil {
		return ""
	}
	if issuer := []rune(named.Issuer); len(issuer) > maxLoggedIssuer {
		return string(issuer[:maxLoggedIssuer])
	}

	return named.Issuer
}

// LinkedUser returns the key of the user whom identity is linked to, or "".
func (s *Server) LinkedUser(ctx context.Context, identity Identity) (string, error) {
	return s.store.linkedUser(ctx, identity)
}

// LinkIdentity links identity to user, whom its later assertions find
// whatever their email address.
func (s *Server) LinkIdentity(ctx context.Context, identity Identity, user string) error {
	return s.store.linkIdentity(ctx, identity, user)
}
