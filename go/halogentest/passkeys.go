package halogentest

import (
	"context"
	"encoding/json/jsontext"
	"testing"

	"go.laravel.com/config"

	"halogenhq.dev/halogen/internal/authenticator"
)

// FakeAuthenticator is an authenticator with one passkey, such as a
// laptop's fingerprint reader, which answers the ceremonies of a panel's
// accounts.PasskeyAuthentication as the browser does. Its user always
// verifies themselves, and it signs for APP_URL, as the panel asks. It
// keeps the user handle that it made its passkey for, which its assertions
// return, so that the passkey signs its user in from the login page too:
//
//	// A browser of a user who confirmed their password, as a change of a factor asks.
//	browser := halogentest.WithPasswordConfirmed(client.ActingAs(&user), &user).Client
//	laptop := halogentest.NewFakeAuthenticator()
//	options := browser.GetJSON("/admin/multi-factor-authentication/passkeys/create").JSON[jsontext.Value]()
//	browser.PostJSON("/admin/multi-factor-authentication/passkeys", map[string]string{
//		"name": "Work laptop", "credential": laptop.Create(t, client.Context(), options),
//	})
//
//	// At the challenge, whose passkeyOptions prop is options.
//	browser.PostJSON("/admin/multi-factor-authentication/challenge", map[string]string{
//		"provider": "passkey", "code": laptop.Get(t, client.Context(), options, 1),
//	})
type FakeAuthenticator struct {
	id         []byte
	userHandle []byte
}

// NewFakeAuthenticator returns an authenticator whose passkey has a fixed
// key and the credential ID halogen-fake-authenticator.
func NewFakeAuthenticator() *FakeAuthenticator {
	return NewFakeAuthenticatorWithID([]byte("halogen-fake-authenticator"))
}

// NewFakeAuthenticatorWithID returns an authenticator whose passkey has the
// credential ID id, for a user who registers a second one.
func NewFakeAuthenticatorWithID(id []byte) *FakeAuthenticator {
	return &FakeAuthenticator{id: id}
}

// Create returns the JSON of the credential that
// navigator.credentials.create returns for options, which the panel's
// passkeys/create answers.
func (f *FakeAuthenticator) Create(t testing.TB, ctx context.Context, options jsontext.Value) string {
	t.Helper()
	device := f.at(t, ctx)
	credential, err := device.Create(options)
	if err != nil {
		t.Fatal(err)
	}
	f.userHandle = device.UserHandle

	return credential
}

// Get returns the JSON of the assertion that navigator.credentials.get
// returns for options, the challenge page's passkeyOptions, with the
// passkey's signature counter at counter, which grows with each use.
func (f *FakeAuthenticator) Get(t testing.TB, ctx context.Context, options jsontext.Value, counter uint32) string {
	t.Helper()
	assertion, err := f.at(t, ctx).Get(options, counter)
	if err != nil {
		t.Fatal(err)
	}

	return assertion
}

func (f *FakeAuthenticator) at(t testing.TB, ctx context.Context) *authenticator.Authenticator {
	t.Helper()
	device, err := authenticator.New(f.id, config.From(ctx).App.URL)
	if err != nil {
		t.Fatal(err)
	}
	device.UserHandle = f.userHandle

	return device
}
