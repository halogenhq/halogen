package oauth

import (
	"context"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"encoding/base64"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"slices"
	"strings"
	"testing"
	"time"

	jose "github.com/go-jose/go-jose/v4"
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"
)

const (
	idp     = "https://acme.idp.example"
	idpKeys = "https://acme.idp.example/oauth2/v1/keys"
)

type signingKey struct {
	private *ecdsa.PrivateKey
	id      string
}

func newKey(t *testing.T, id string) signingKey {
	t.Helper()
	private, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}

	return signingKey{private, id}
}

func (k signingKey) public() jose.JSONWebKey {
	return jose.JSONWebKey{Key: &k.private.PublicKey, KeyID: k.id, Algorithm: "ES256", Use: "sig"}
}

func keySet(keys ...jose.JSONWebKey) map[string]any { return map[string]any{"keys": keys} }

func sign(t *testing.T, algorithm jose.SignatureAlgorithm, key any, headers map[jose.HeaderKey]any, claims map[string]any) string {
	t.Helper()
	signer, err := jose.NewSigner(jose.SigningKey{Algorithm: algorithm, Key: key}, &jose.SignerOptions{ExtraHeaders: headers})
	if err != nil {
		t.Fatal(err)
	}
	payload, err := json.Marshal(claims)
	if err != nil {
		t.Fatal(err)
	}
	signed, err := signer.Sign(payload)
	if err != nil {
		t.Fatal(err)
	}
	assertion, err := signed.CompactSerialize()
	if err != nil {
		t.Fatal(err)
	}

	return assertion
}

func (k signingKey) sign(t *testing.T, claims map[string]any) string {
	t.Helper()

	return sign(t, jose.ES256, k.private, map[jose.HeaderKey]any{"typ": idJAGType, "kid": k.id}, claims)
}

// A nil value leaves the claim out.
func claimsAt(at time.Time, changes ...map[string]any) map[string]any {
	claims := map[string]any{
		"jti": "9e43f81b64a33f20116179", "iss": idp, "sub": "U019488227", "email": "linh@forge.test", "email_verified": true, "aud": issuer,
		"resource": mcpURL, "client_id": claudeURL, "exp": at.Add(5 * time.Minute).Unix(), "iat": at.Unix(),
		"scope": "read write:posts chat.history",
	}
	for _, change := range changes {
		maps.Copy(claims, change)
	}
	maps.DeleteFunc(claims, func(_ string, value any) bool { return value == nil })

	return claims
}

func trusted() *IdentityProvider {
	return &IdentityProvider{Issuer: idp, JWKSURI: idpKeys, Algorithms: []jose.SignatureAlgorithm{jose.RS256, jose.ES256}}
}

type idpTest struct {
	client *laraveltest.Client
	http   *httpclienttest.Fake
	key    signingKey
}

func newIDP(t *testing.T) idpTest {
	t.Helper()
	client, key := laraveltest.New(t, laravel.Options{}).FreezeSecond(), newKey(t, "k1")

	return idpTest{client, httpclienttest.New(client).Respond(idpKeys, httpclienttest.JSON(keySet(key.public()))).PreventStrayRequests(), key}
}

func accept(ctx context.Context, provider *IdentityProvider, assertion string) (*Assertion, error) {
	return provider.Accept(ctx, AssertionRequest{Assertion: assertion, ClientID: claudeURL, Issuer: issuer, Resource: mcpURL})
}

func refusal(t *testing.T, err error) *Error {
	t.Helper()
	refused, ok := errors.AsType[*Error](err)
	if !ok {
		t.Fatalf("the assertion gets %v, not a refusal", err)
	}

	return refused
}

func TestAValidAssertionGrantsItsKnownScopesToItsSubject(t *testing.T) {
	test := newIDP(t)
	assertion, err := accept(test.client.Context(), trusted(), test.key.sign(t, claimsAt(test.client.Now())))
	if err != nil {
		t.Fatal(err)
	}
	if want := (Identity{Issuer: idp, Subject: "U019488227"}); assertion.Identity != want || assertion.Email != "linh@forge.test" {
		t.Errorf("the assertion names %v, %s", assertion.Identity, assertion.Email)
	}
	if assertion.Grant.String() != "read write:posts" || !assertion.ExpiresAt.Equal(test.client.Now().Add(5*time.Minute)) {
		t.Errorf("the assertion grants %s until %s", assertion.Grant, assertion.ExpiresAt)
	}
}

func TestAnAddressThatTheProviderDidntVerifyNamesNobody(t *testing.T) {
	test := newIDP(t)
	for i, verified := range []any{nil, false, "true"} {
		claims := claimsAt(test.client.Now(), map[string]any{"jti": fmt.Sprint("unverified-", i), "email_verified": verified})
		assertion, err := accept(test.client.Context(), trusted(), test.key.sign(t, claims))
		if err != nil || assertion.Email != "" {
			t.Errorf("an assertion whose email_verified is %v names %q, %v", verified, assertion.Email, err)
		}
	}
}

func TestEachClaimIsChecked(t *testing.T) {
	for name, check := range map[string]struct {
		change map[string]any
		reason string
	}{
		"another issuer":            {map[string]any{"iss": "https://evil.example"}, "issuer"},
		"no issuer":                 {map[string]any{"iss": nil}, "malformed"},
		"another audience":          {map[string]any{"aud": "https://other.test"}, "audience"},
		"one audience too many":     {map[string]any{"aud": []string{issuer, "https://other.test"}}, "audience"},
		"no audience":               {map[string]any{"aud": nil}, "malformed"},
		"another client":            {map[string]any{"client_id": "https://evil.example/client"}, "another client"},
		"no client":                 {map[string]any{"client_id": nil}, "malformed"},
		"another resource":          {map[string]any{"resource": "https://other.test/mcp"}, "another resource"},
		"one resource too many":     {map[string]any{"resource": []string{mcpURL, "https://other.test/mcp"}}, "another resource"},
		"no expiry":                 {map[string]any{"exp": nil}, "malformed"},
		"no time of issue":          {map[string]any{"iat": nil}, "malformed"},
		"no jti":                    {map[string]any{"jti": nil}, "malformed"},
		"an empty jti":              {map[string]any{"jti": ""}, "no jti"},
		"no subject":                {map[string]any{"sub": ""}, "no subject"},
		"a subject of another kind": {map[string]any{"sub": 7}, "malformed"},
	} {
		test := newIDP(t)
		_, err := accept(test.client.Context(), trusted(), test.key.sign(t, claimsAt(test.client.Now(), check.change)))
		if refused := refusal(t, err); refused.Code != "invalid_grant" || !strings.Contains(refused.Description, check.reason) {
			t.Errorf("%s is refused with %v", name, refused)
		}
	}
}

func TestAClaimOfOneValueMayBeAList(t *testing.T) {
	for _, change := range []map[string]any{{"aud": []string{issuer}}, {"resource": []string{mcpURL}}, {"resource": nil}} {
		test := newIDP(t)
		if _, err := accept(test.client.Context(), trusted(), test.key.sign(t, claimsAt(test.client.Now(), change))); err != nil {
			t.Errorf("%v is refused: %v", change, err)
		}
	}
}

func TestTheTimesHoldWithinAMinute(t *testing.T) {
	for _, check := range []struct {
		claim  string
		after  time.Duration
		reason string
	}{
		{"exp", -61 * time.Second, "expired"},
		{"exp", -30 * time.Second, ""},
		{"exp", 2 * time.Hour, "longer"},
		{"iat", 2 * time.Minute, "yet"},
		{"nbf", 2 * time.Minute, "yet"},
		{"nbf", 30 * time.Second, ""},
	} {
		test := newIDP(t)
		claims := claimsAt(test.client.Now(), map[string]any{check.claim: test.client.Now().Add(check.after).Unix()})
		_, err := accept(test.client.Context(), trusted(), test.key.sign(t, claims))
		if check.reason == "" {
			if err != nil {
				t.Errorf("%s %s from now is refused: %v", check.claim, check.after, err)
			}
			continue
		}
		if refused := refusal(t, err); !strings.Contains(refused.Description, check.reason) {
			t.Errorf("%s %s from now is refused with %v", check.claim, check.after, refused)
		}
	}
}

func TestTheTenantIsTheTrustedOne(t *testing.T) {
	provider := trusted()
	provider.Tenant = "acme"
	for tenant, allowed := range map[string]bool{"": false, "globex": false, "acme": true} {
		test := newIDP(t)
		assertion, err := accept(test.client.Context(), provider, test.key.sign(t, claimsAt(test.client.Now(), map[string]any{"tenant": tenant})))
		if allowed {
			if err != nil || assertion.Tenant != tenant {
				t.Errorf("the trusted tenant gives %v, %v", assertion, err)
			}
			continue
		}
		if refused := refusal(t, err); !strings.Contains(refused.Description, "tenant") {
			t.Errorf("the tenant %q is refused with %v", tenant, refused)
		}
	}
}

func TestTheTypIsAnIDJAGs(t *testing.T) {
	for typ, allowed := range map[string]bool{"JWT": false, "": false, "application/OAUTH-ID-JAG+JWT": true} {
		test := newIDP(t)
		headers := map[jose.HeaderKey]any{"kid": "k1"}
		if typ != "" {
			headers["typ"] = typ
		}
		_, err := accept(test.client.Context(), trusted(), sign(t, jose.ES256, test.key.private, headers, claimsAt(test.client.Now())))
		if allowed {
			if err != nil {
				t.Errorf("%s is refused: %v", typ, err)
			}
			continue
		}
		if refused := refusal(t, err); !strings.Contains(refused.Description, "typ") {
			t.Errorf("the typ %q is refused with %v", typ, refused)
		}
	}
}

func TestOnlyAnAllowedAlgorithmAndAKeyOfTheIssuerVerify(t *testing.T) {
	test := newIDP(t)
	ctx, claims := test.client.Context(), claimsAt(test.client.Now())
	header := map[jose.HeaderKey]any{"typ": idJAGType, "kid": "k1"}
	encode := base64.RawURLEncoding.EncodeToString
	payload, err := json.Marshal(claims)
	if err != nil {
		t.Fatal(err)
	}
	onlyRSA := trusted()
	onlyRSA.Algorithms = []jose.SignatureAlgorithm{jose.RS256}
	for name, check := range map[string]struct {
		provider  *IdentityProvider
		assertion string
		reason    string
	}{
		"another key of the same kid":     {trusted(), newKey(t, "k1").sign(t, claims), "no key"},
		"an algorithm that isn't allowed": {onlyRSA, test.key.sign(t, claims), "algorithm"},
		"a shared secret":                 {trusted(), sign(t, jose.HS256, []byte(strings.Repeat("s", 32)), header, claims), "algorithm"},
		"no signature":                    {trusted(), encode([]byte(`{"alg":"none","typ":"oauth-id-jag+jwt"}`)) + "." + encode(payload) + ".", ""},
		"a payload changed after its signature": {trusted(), func() string {
			parts := strings.Split(test.key.sign(t, claims), ".")
			parts[1] = encode([]byte(strings.Replace(string(payload), "U019488227", "U000000001", 1)))
			return strings.Join(parts, ".")
		}(), "no key"},
		"not a JWT": {trusted(), "not a jwt", "isn't a JWT"},
	} {
		_, err := accept(ctx, check.provider, check.assertion)
		if refused := refusal(t, err); refused.Code != "invalid_grant" || !strings.Contains(refused.Description, check.reason) {
			t.Errorf("%s is refused with %v", name, refused)
		}
	}
}

func TestAKeyForAnotherUseNeverVerifies(t *testing.T) {
	key := newKey(t, "k1")
	encryption, other, signing := key.public(), key.public(), key.public()
	encryption.Use, other.Algorithm = "enc", "ES384"
	written, err := json.Marshal(signing)
	if err != nil {
		t.Fatal(err)
	}
	var operations map[string]any
	if err := json.Unmarshal(written, &operations); err != nil {
		t.Fatal(err)
	}
	operations["key_ops"] = []string{"sign"}
	for _, set := range []map[string]any{keySet(encryption), keySet(other), {"keys": []any{operations}}} {
		client := laraveltest.New(t, laravel.Options{})
		httpclienttest.New(client).Respond(idpKeys, httpclienttest.JSON(set))
		_, err := accept(client.Context(), trusted(), key.sign(t, claimsAt(client.Now())))
		if refused := refusal(t, err); !strings.Contains(refused.Description, "no key") {
			t.Errorf("%v verifies: %v", set, refused)
		}
	}
}

func TestEachKeyIsTriedForAnAssertionWithoutAKid(t *testing.T) {
	client, key := laraveltest.New(t, laravel.Options{}), newKey(t, "k1")
	unknown := map[string]any{"kty": "AKP", "kid": "k9"}
	httpclienttest.New(client).Respond(idpKeys, httpclienttest.JSON(map[string]any{"keys": []any{unknown, newKey(t, "k0").public(), key.public()}}))
	assertion := sign(t, jose.ES256, key.private, map[jose.HeaderKey]any{"typ": idJAGType}, claimsAt(client.Now()))
	if _, err := accept(client.Context(), trusted(), assertion); err != nil {
		t.Errorf("the second key isn't tried: %v", err)
	}
}

func TestEachAssertionIsAcceptedOnceAndTheKeysAreFetchedOnce(t *testing.T) {
	test := newIDP(t)
	ctx := test.client.Context()
	assertion := test.key.sign(t, claimsAt(test.client.Now()))
	if _, err := accept(ctx, trusted(), assertion); err != nil {
		t.Fatal(err)
	}
	if _, err := accept(ctx, trusted(), assertion); refusal(t, err).Description != "the assertion was already used" {
		t.Errorf("a replay gets %v", err)
	}
	if _, err := accept(ctx, trusted(), test.key.sign(t, claimsAt(test.client.Now(), map[string]any{"jti": "next"}))); err != nil {
		t.Errorf("the next assertion gets %v", err)
	}
	test.http.AssertSentCount(1)
}

func TestARefusedAssertionKeepsItsJTI(t *testing.T) {
	test := newIDP(t)
	if _, err := accept(test.client.Context(), trusted(), test.key.sign(t, claimsAt(test.client.Now(), map[string]any{"aud": "https://other.test"}))); err == nil {
		t.Fatal("another server's assertion passes")
	}
	if _, err := accept(test.client.Context(), trusted(), test.key.sign(t, claimsAt(test.client.Now()))); err != nil {
		t.Errorf("a refused assertion used up the jti: %v", err)
	}
}

func TestARotatedKeyFetchesTheSetAgainOnceAMinute(t *testing.T) {
	client, old, rotated := laraveltest.New(t, laravel.Options{}).Freeze(), newKey(t, "k1"), newKey(t, "k2")
	http := httpclienttest.New(client).Respond(idpKeys, httpclienttest.NewSequence(
		httpclienttest.JSON(keySet(old.public())), httpclienttest.JSON(keySet(old.public(), rotated.public())),
	))
	if _, err := accept(client.Context(), trusted(), old.sign(t, claimsAt(client.Now(), map[string]any{"jti": "first"}))); err != nil {
		t.Fatal(err)
	}
	if _, err := accept(client.Context(), trusted(), rotated.sign(t, claimsAt(client.Now(), map[string]any{"jti": "rotated"}))); err != nil {
		t.Errorf("the rotated key is refused: %v", err)
	}
	_, err := accept(client.Context(), trusted(), newKey(t, "k3").sign(t, claimsAt(client.Now(), map[string]any{"jti": "forged"})))
	if refused := refusal(t, err); !strings.Contains(refused.Description, "no key") {
		t.Errorf("an unknown key is refused with %v", refused)
	}
	http.AssertSentCount(2)
}

func TestAnUnreachableProviderIsTemporarilyUnavailable(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	httpclienttest.New(client).Respond(idpKeys, httpclienttest.FailedConnection())
	_, err := accept(client.Context(), trusted(), newKey(t, "k1").sign(t, claimsAt(client.Now())))
	if refused := refusal(t, err); refused.Code != "temporarily_unavailable" || refused.Status() != 503 {
		t.Errorf("an unreachable provider answers %v", refused)
	}
}

func TestAnAssertionIsRefusedWhileTheGrantIsOff(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	http := httpclienttest.New(client)
	_, err := accept(client.Context(), nil, newKey(t, "k1").sign(t, claimsAt(client.Now())))
	if refused := refusal(t, err); refused.Code != "unsupported_grant_type" {
		t.Errorf("the grant that is off answers %v", refused)
	}
	http.AssertNothingSent()
}

func TestTheProvidersOtherScopesAreDropped(t *testing.T) {
	if grant, err := assertedGrant(nil); err != nil || grant.String() != "read" {
		t.Errorf("no scope grants %s, %v", grant, err)
	}
	if grant, err := assertedGrant(new("read:posts actions openid")); err != nil || grant.String() != "read:posts actions" {
		t.Errorf("the panel's scopes among others grant %s, %v", grant, err)
	}
	for _, scope := range []string{"openid chat.read", ""} {
		if _, err := assertedGrant(&scope); refusal(t, err).Code != "invalid_scope" {
			t.Errorf("%q gets %v", scope, err)
		}
	}
}

func TestTheEnvironmentNamesTheProviderWithAsymmetricAlgorithmsAlone(t *testing.T) {
	read := func(vars map[string]string) (*IdentityProvider, error) {
		return ReadIdentityProvider(config.NewEnv(vars))
	}
	if provider, err := read(nil); provider != nil || err != nil {
		t.Errorf("an empty environment trusts %v, %v", provider, err)
	}
	if _, err := read(map[string]string{"HALOGEN_MCP_IDP_ISSUER": idp}); err == nil {
		t.Error("an issuer without its keys passes")
	}
	for algorithms, want := range map[string][]jose.SignatureAlgorithm{
		"": {jose.RS256, jose.ES256}, "PS256, EdDSA": {jose.PS256, jose.EdDSA}, "HS256": nil, "none": nil, "RS1": nil, "RS256,HS256": nil,
	} {
		provider, err := read(map[string]string{
			"HALOGEN_MCP_IDP_ISSUER": idp, "HALOGEN_MCP_IDP_JWKS_URI": idpKeys, "HALOGEN_MCP_IDP_ALGORITHMS": algorithms,
		})
		if want == nil {
			if err == nil {
				t.Errorf("%s passes", algorithms)
			}
			continue
		}
		if err != nil || !slices.Equal(provider.Algorithms, want) {
			t.Errorf("%q allows %v, %v", algorithms, provider, err)
		}
	}
}

func TestARefusalsEventNamesTheIssuerAndNoMore(t *testing.T) {
	key := newKey(t, "k1")
	if named := NamedIssuer(key.sign(t, claimsAt(time.Now(), map[string]any{"iss": strings.Repeat("x", 400)}))); len(named) != maxLoggedIssuer {
		t.Errorf("the event holds %d characters", len(named))
	}
	if named := NamedIssuer("not a jwt"); named != "" {
		t.Errorf("what isn't a JWT names %q", named)
	}
}
