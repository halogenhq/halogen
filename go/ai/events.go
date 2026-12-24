package ai

import (
	"context"
	"log/slog"
	"time"
)

// AccessTokenCreated is a personal access token that a user created. It never
// holds the token's plain text.
type AccessTokenCreated struct {
	// Panel is the panel's path, such as /admin.
	Panel string
	// Actor is the ID of the user who created the token, whose it is.
	Actor string
	// Token is the token's ID.
	Token string
	// Name is the token's name, such as Claude Code.
	Name string
	// Grant is what the token lets a client ask for.
	Grant Grant
	// ExpiresAt is when the token stops working.
	ExpiresAt time.Time
	// IP is the client's IP address, and empty outside a request.
	IP string
}

func (e AccessTokenCreated) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel access token created", "panel", e.Panel, "actor", e.Actor, "token", e.Token, "grant", e.Grant.String(), "expires_at", e.ExpiresAt, "ip", e.IP)
}

// AccessTokenRevoked is a personal access token that its user, or an
// administrator, revoked, or that a reset of the user's password ended.
type AccessTokenRevoked struct {
	Panel string
	// Actor is the ID of the user who revoked the token.
	Actor string
	// User is the ID of the user whose token it was.
	User  string
	Token string
	// Name is the token's name, such as Claude Code.
	Name string
	// IP is the client's IP address, and empty outside a request.
	IP string
}

func (e AccessTokenRevoked) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel access token revoked", "panel", e.Panel, "actor", e.Actor, "user", e.User, "token", e.Token, "ip", e.IP)
}

// ClientAuthorized is an AI client that gained access to a user's account: the
// user allowed it on the consent page, or an organization's identity provider
// granted it.
type ClientAuthorized struct {
	Panel string
	// Actor is the ID of the user whom the client acts as.
	Actor string
	// Client is the client's client_id, such as its metadata document's URL.
	Client string
	// Grant is what the client may ask for.
	Grant Grant
	// Issuer is the identity provider that granted the access, and empty for
	// the user's own consent.
	Issuer string
	// Name is the name that the client gives itself, such as Claude.
	Name string
	IP   string
}

// ClientRevoked is an AI client whose access to a user's account the user, or
// an administrator, revoked, or a reset of the user's password ended, and the
// client's tokens with it.
type ClientRevoked struct {
	Panel string
	// Actor is the ID of the user who revoked the access.
	Actor string
	// User is the ID of the user whom the client acted as.
	User   string
	Client string
	// Name is the name that the client gives itself, such as Claude.
	Name string
	IP   string
}

// ScopeElevated is an AI client that a user granted scopes which their earlier
// consent left out.
type ScopeElevated struct {
	Panel  string
	Actor  string
	Client string
	// Added is the scopes that the client gained.
	Added Grant
	// Name is the name that the client gives itself, such as Claude.
	Name string
	IP   string
}

// GrantRefused is an identity provider's assertion that the panel refused, for
// which it issued nothing. It holds the reason and never the assertion.
type GrantRefused struct {
	Panel string
	// Issuer is the issuer that the assertion named, unverified, and empty
	// when it could not be read.
	Issuer string
	// Client is the client that sent the assertion.
	Client string
	// Reason is why the panel refused, such as "the assertion expired".
	Reason string
	IP     string
}
