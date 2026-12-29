package oauth

import (
	"context"
	"encoding/json/v2"
	"errors"
	"net/url"
	"slices"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/credentials"
)

const (
	maxDocumentBytes = 5 << 10

	// A document that isn't fresh stands in while its URL can't be reached.
	staleFor = 24 * time.Hour
)

// A client's Client ID Metadata Document (draft-ietf-oauth-client-id-metadata-document).
type clientMetadata struct {
	ClientID                 string   `json:"client_id"`
	ClientName               *string  `json:"client_name,omitempty"`
	ClientURI                *string  `json:"client_uri,omitempty"`
	LogoURI                  *string  `json:"logo_uri,omitempty"`
	RedirectURIs             []string `json:"redirect_uris"`
	TokenEndpointAuthMethod  *string  `json:"token_endpoint_auth_method,omitempty"`
	TokenEndpointAuthMethods []string `json:"token_endpoint_auth_methods_supported,omitempty"`
}

type cachedMetadata struct {
	Metadata   clientMetadata `json:"metadata"`
	FreshUntil time.Time      `json:"fresh_until"`
}

// The document is public, so it can't hold a secret that the client and the server share.
var secretMethods = []string{"client_secret_post", "client_secret_basic", "client_secret_jwt"}

// HTTPS with a host, no user info, a path other than / without . or .. segments, and no fragment.
func isMetadataURL(clientID string) bool {
	parsed, err := url.Parse(clientID)
	if err != nil || parsed.Scheme != "https" || parsed.Hostname() == "" || parsed.User != nil || strings.Contains(clientID, "#") {
		return false
	}
	segments := strings.Split(parsed.EscapedPath(), "/")

	return len(parsed.EscapedPath()) > 1 && !slices.Contains(segments, ".") && !slices.Contains(segments, "..")
}

// Nothing that fails is cached. A failing cache costs the next request a fetch, and not this one.
func readClientMetadata(ctx context.Context, clientID string) (clientMetadata, error) {
	key := "halogen.oauth.client_metadata:" + credentials.Hash(clientID)
	cached, ok, err := cache.Get[cachedMetadata](ctx, key)
	if err != nil {
		laravel.Report(ctx, err)
		ok = false
	}
	if ok && cached.FreshUntil.After(date.Now(ctx)) {
		return cached.Metadata, nil
	}
	document, err := fetch(ctx, clientID, maxDocumentBytes)
	if err != nil {
		if _, unavailable := errors.AsType[*unavailableFetch](err); unavailable && ok {
			return cached.Metadata, nil
		}

		return clientMetadata{}, err
	}
	metadata, problem := parseClientMetadata(clientID, document.body)
	if problem != "" {
		return clientMetadata{}, &refusedFetch{problem}
	}
	entry := cachedMetadata{Metadata: metadata, FreshUntil: date.Now(ctx).Add(document.fresh)}
	if err := cache.Put(ctx, key, entry, document.fresh+staleFor); err != nil {
		laravel.Report(ctx, err)
	}

	return metadata, nil
}

func parseClientMetadata(clientID string, body []byte) (metadata clientMetadata, problem string) {
	var members map[string]any
	if json.Unmarshal(body, &members) != nil || json.Unmarshal(body, &metadata) != nil {
		return clientMetadata{}, "the client metadata document is malformed"
	}
	methods := metadata.TokenEndpointAuthMethods
	if metadata.TokenEndpointAuthMethod != nil {
		methods = append(methods, *metadata.TokenEndpointAuthMethod)
	}
	has := func(member string) bool {
		_, ok := members[member]
		return ok
	}
	switch {
	case metadata.ClientID != clientID:
		return clientMetadata{}, "the document's client_id isn't the URL it came from"
	case has("client_secret") || has("client_secret_expires_at"):
		return clientMetadata{}, "the document holds a client secret"
	case slices.ContainsFunc(methods, func(method string) bool { return slices.Contains(secretMethods, method) }):
		return clientMetadata{}, "the document names a client authentication method that rests on a shared secret"
	case has("jwks") && has("jwks_uri"):
		return clientMetadata{}, "the document holds both jwks and jwks_uri"
	case !hasRedirectURIs(metadata.RedirectURIs):
		return clientMetadata{}, "the document's redirect_uris aren't one to ten URIs, each HTTPS or HTTP on the loopback address, without a fragment"
	}

	return metadata, ""
}
