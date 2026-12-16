package halogentest

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json/v2"
	"math/big"
	"strings"
	"testing"
)

func segmentOf(t *testing.T, text string) []byte {
	t.Helper()
	content, err := base64.RawURLEncoding.DecodeString(text)
	if err != nil {
		t.Fatal(err)
	}

	return content
}

func claimsOf(t *testing.T, segment string) map[string]any {
	t.Helper()
	var claims map[string]any
	if err := json.Unmarshal(segmentOf(t, segment), &claims); err != nil {
		t.Fatal(err)
	}

	return claims
}

func TestAnIDJAGVerifiesAgainstTheJWKSetAsTheIssuers(t *testing.T) {
	idp := NewFakeIdentityProvider(t, "https://acme.idp.example", "acme-2026")
	parts := strings.Split(idp.IDJAG(t, map[string]any{"sub": "00u-minh", "exp": 4_000_000_000}), ".")
	if len(parts) != 3 {
		t.Fatalf("the ID-JAG has %d parts", len(parts))
	}
	header, claims := claimsOf(t, parts[0]), claimsOf(t, parts[1])
	if header["alg"] != "ES256" || header["typ"] != "oauth-id-jag+jwt" || header["kid"] != "acme-2026" {
		t.Errorf("the header is %v", header)
	}
	if claims["iss"] != "https://acme.idp.example" || claims["sub"] != "00u-minh" {
		t.Errorf("the claims are %v", claims)
	}

	served, err := json.Marshal(idp.JWKSet())
	if err != nil {
		t.Fatal(err)
	}
	var set struct {
		Keys []struct{ Kid, X, Y string }
	}
	if err := json.Unmarshal(served, &set, json.MatchCaseInsensitiveNames(true)); err != nil || len(set.Keys) != 1 || set.Keys[0].Kid != "acme-2026" {
		t.Fatalf("the JWK set is %s: %v", served, err)
	}
	point := append([]byte{4}, append(segmentOf(t, set.Keys[0].X), segmentOf(t, set.Keys[0].Y)...)...)
	key, err := ecdsa.ParseUncompressedPublicKey(elliptic.P256(), point)
	if err != nil {
		t.Fatal(err)
	}
	signature, digest := segmentOf(t, parts[2]), sha256.Sum256([]byte(parts[0]+"."+parts[1]))
	if len(signature) != 64 || !ecdsa.Verify(key, digest[:], new(big.Int).SetBytes(signature[:32]), new(big.Int).SetBytes(signature[32:])) {
		t.Error("the signature doesn't verify against the JWK set")
	}
}

func TestAnIDJAGKeepsTheIssuerThatItsClaimsGive(t *testing.T) {
	idp := NewFakeIdentityProvider(t, "https://acme.idp.example", "acme-2026")
	token := idp.IDJAG(t, map[string]any{"iss": "https://other.idp.example"})
	if claims := claimsOf(t, strings.Split(token, ".")[1]); claims["iss"] != "https://other.idp.example" {
		t.Errorf("the issuer is %v", claims["iss"])
	}
}
