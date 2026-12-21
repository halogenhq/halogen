// Package authenticator is an authenticator in software, with one passkey,
// that answers the ceremonies of a panel's passkeys as the browser does. The
// test kit hands it to hosts, and the panel's own tests give it answers that
// a ceremony must refuse.
package authenticator

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/binary"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/url"
	"slices"

	"github.com/go-webauthn/webauthn/protocol/webauthncbor"
	"github.com/go-webauthn/webauthn/protocol/webauthncose"
)

// Authenticator is an authenticator whose user is at Origin.
type Authenticator struct {
	// ID is the credential ID of its passkey.
	ID []byte
	// Origin is the origin of the page that asks for the passkey.
	Origin string
	// RelyingPartyID is the domain that the passkey belongs to.
	RelyingPartyID string
	// IsUserVerified is whether the user verified themselves, as with a
	// fingerprint.
	IsUserVerified bool
	// UserHandle is the handle of the user that Create made the passkey
	// for, which Get returns, as a passkey that signs its user in does.
	UserHandle []byte

	key *ecdsa.PrivateKey
}

// New returns an authenticator at appURL, whose passkey has a fixed P-256
// key and the credential ID id, and whose user verifies themselves.
func New(id []byte, appURL string) (*Authenticator, error) {
	root, err := url.Parse(appURL)
	if err != nil {
		return nil, err
	}
	key, err := ecdsa.ParseRawPrivateKey(elliptic.P256(), slices.Repeat([]byte{7}, 32))
	if err != nil {
		return nil, err
	}

	return &Authenticator{ID: id, Origin: root.Scheme + "://" + root.Host, RelyingPartyID: root.Hostname(), IsUserVerified: true, key: key}, nil
}

// Create returns the JSON of the credential that
// navigator.credentials.create returns for options, with WebAuthn's none
// attestation, and keeps the user's handle.
func (a *Authenticator) Create(options jsontext.Value) (string, error) {
	client, err := a.clientData("webauthn.create", options)
	if err != nil {
		return "", err
	}
	var asked struct {
		PublicKey struct {
			User struct {
				ID string `json:"id"`
			} `json:"user"`
		} `json:"publicKey"`
	}
	if err := json.Unmarshal(options, &asked); err != nil {
		return "", err
	}
	if a.UserHandle, err = base64.RawURLEncoding.DecodeString(asked.PublicKey.User.ID); err != nil {
		return "", err
	}
	// An uncompressed point: a 4, then x and y.
	point, err := a.key.PublicKey.Bytes()
	if err != nil {
		return "", err
	}
	public, err := webauthncbor.Marshal(webauthncose.EC2PublicKeyData{
		PublicKeyData: webauthncose.PublicKeyData{KeyType: int64(webauthncose.EllipticKey), Algorithm: int64(webauthncose.AlgES256)},
		Curve:         int64(webauthncose.P256), XCoord: point[1:33], YCoord: point[33:],
	})
	if err != nil {
		return "", err
	}
	const attested = 0x40
	// The zero AAGUID names no model.
	data := slices.Concat(a.data(attested, 0), make([]byte, 16), binary.BigEndian.AppendUint16(nil, uint16(len(a.ID))), a.ID, public)
	attestation, err := webauthncbor.Marshal(map[string]any{"fmt": "none", "attStmt": map[string]any{}, "authData": data})
	if err != nil {
		return "", err
	}

	return a.credential(map[string]string{"attestationObject": encoded(attestation), "clientDataJSON": encoded(client)})
}

// Get returns the JSON of the assertion that navigator.credentials.get
// returns for options, with the passkey's signature counter at counter.
func (a *Authenticator) Get(options jsontext.Value, counter uint32) (string, error) {
	client, err := a.clientData("webauthn.get", options)
	if err != nil {
		return "", err
	}
	data := a.data(0, counter)
	hashed := sha256.Sum256(client)
	signed := sha256.Sum256(slices.Concat(data, hashed[:]))
	signature, err := ecdsa.SignASN1(rand.Reader, a.key, signed[:])
	if err != nil {
		return "", err
	}

	response := map[string]string{"authenticatorData": encoded(data), "clientDataJSON": encoded(client), "signature": encoded(signature)}
	if a.UserHandle != nil {
		response["userHandle"] = encoded(a.UserHandle)
	}

	return a.credential(response)
}

func (a *Authenticator) credential(response map[string]string) (string, error) {
	credential, err := json.Marshal(map[string]any{
		"id": encoded(a.ID), "rawId": encoded(a.ID), "type": "public-key", "response": response,
	})

	return string(credential), err
}

func (a *Authenticator) data(flags byte, counter uint32) []byte {
	const present, verified = 0x01, 0x04
	flags |= present
	if a.IsUserVerified {
		flags |= verified
	}
	party := sha256.Sum256([]byte(a.RelyingPartyID))

	return binary.BigEndian.AppendUint32(append(party[:], flags), counter)
}

func (a *Authenticator) clientData(ceremony string, options jsontext.Value) ([]byte, error) {
	var asked struct {
		PublicKey struct {
			Challenge string `json:"challenge"`
		} `json:"publicKey"`
	}
	if err := json.Unmarshal(options, &asked); err != nil {
		return nil, err
	}
	if asked.PublicKey.Challenge == "" {
		return nil, fmt.Errorf("the ceremony's options hold no challenge: %s", options)
	}

	return json.Marshal(map[string]any{
		"type": ceremony, "challenge": asked.PublicKey.Challenge, "origin": a.Origin, "crossOrigin": false,
	})
}

func encoded(value []byte) string {
	return base64.RawURLEncoding.EncodeToString(value)
}
