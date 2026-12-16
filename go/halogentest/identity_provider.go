package halogentest

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json/v2"
	"maps"
	"testing"
)

// FakeIdentityProvider is an organization's identity provider for the tests of enterprise-managed
// authorization: it signs ID-JAGs with an ES256 key of its own, and gives its JWK set, which a test
// serves with Laravel's HTTP fake at the address that the panel trusts:
//
//	idp := halogentest.NewFakeIdentityProvider(t, "https://acme.okta.example", "acme-2026")
//	httpclienttest.New(client).Respond("acme.okta.example/*", httpclienttest.JSON(idp.JWKSet()))
//	assertion := idp.IDJAG(t, map[string]any{
//		"sub": "00u-minh", "email": minh.Email, "email_verified": true, "aud": issuer, "exp": expiry.Unix(),
//	})
type FakeIdentityProvider struct {
	issuer, kid string
	key         *ecdsa.PrivateKey
}

// NewFakeIdentityProvider returns the identity provider issuer, whose generated key has the ID kid
// in its JWK set.
func NewFakeIdentityProvider(t testing.TB, issuer, kid string) *FakeIdentityProvider {
	t.Helper()
	key, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}

	return &FakeIdentityProvider{issuer: issuer, kid: kid, key: key}
}

// JWKSet returns the JWK set that the identity provider serves, {"keys": [..]}.
func (p *FakeIdentityProvider) JWKSet() map[string]any {
	var x, y [32]byte
	// Bytes fails only on another curve than the key's.
	if point, err := p.key.PublicKey.Bytes(); err == nil {
		copy(x[:], point[1:33])
		copy(y[:], point[33:])
	}

	return map[string]any{"keys": []map[string]string{{
		"kty": "EC", "crv": "P-256", "alg": "ES256", "use": "sig", "kid": p.kid,
		"x": base64.RawURLEncoding.EncodeToString(x[:]), "y": base64.RawURLEncoding.EncodeToString(y[:]),
	}}}
}

// IDJAG returns an ID-JAG of claims, such as jti, sub, email, aud, resource, client_id, exp, iat
// and scope, signed with ES256, typed oauth-id-jag+jwt and named by the key's ID. Its iss is the
// identity provider's, unless claims give one.
func (p *FakeIdentityProvider) IDJAG(t testing.TB, claims map[string]any) string {
	t.Helper()
	issued := map[string]any{"iss": p.issuer}
	maps.Copy(issued, claims)
	segment := func(value any) string {
		encoded, err := json.Marshal(value)
		if err != nil {
			t.Fatalf("an ID-JAG's claims are JSON: %v", err)
		}

		return base64.RawURLEncoding.EncodeToString(encoded)
	}
	signed := segment(map[string]string{"alg": "ES256", "typ": "oauth-id-jag+jwt", "kid": p.kid}) + "." + segment(issued)
	digest := sha256.Sum256([]byte(signed))
	r, s, err := ecdsa.Sign(rand.Reader, p.key, digest[:])
	if err != nil {
		t.Fatal(err)
	}
	var signature [64]byte
	r.FillBytes(signature[:32])
	s.FillBytes(signature[32:])

	return signed + "." + base64.RawURLEncoding.EncodeToString(signature[:])
}
