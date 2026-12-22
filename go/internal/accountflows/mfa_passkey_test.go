package accountflows

import (
	"encoding/json"
	"encoding/json/jsontext"
	"reflect"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"github.com/go-webauthn/webauthn/webauthn"
	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/authenticator"
	"halogenhq.dev/halogen/schema"
)

const passkeyURL = "https://shop.example.com"

// A step of a ceremony that the authenticator takes part in.
func begun(t *testing.T, options any, state *webauthn.SessionData, err error) (jsontext.Value, webauthn.SessionData) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	asked, err := json.Marshal(options)
	if err != nil {
		t.Fatal(err)
	}

	return asked, *state
}

func laptop(t *testing.T, change ...func(a *authenticator.Authenticator)) *authenticator.Authenticator {
	t.Helper()
	device, err := authenticator.New([]byte("laptop"), passkeyURL)
	if err != nil {
		t.Fatal(err)
	}
	for _, change := range change {
		change(device)
	}

	return device
}

// What a ceremony refuses of an authenticator, whichever ceremony it is.
var refusedAuthenticators = map[string]func(a *authenticator.Authenticator){
	"another origin":             func(a *authenticator.Authenticator) { a.Origin = "https://shop.example.net" },
	"another scheme":             func(a *authenticator.Authenticator) { a.Origin = "http://shop.example.com" },
	"a subdomain":                func(a *authenticator.Authenticator) { a.Origin = "https://blog.shop.example.com" },
	"another relying party ID":   func(a *authenticator.Authenticator) { a.RelyingPartyID = "shop.example.net" },
	"a user who wasn't verified": func(a *authenticator.Authenticator) { a.IsUserVerified = false },
}

func TestARegistrationTakesOnlyTheAnswerToItsOwnCeremony(t *testing.T) {
	party, err := newRelyingParty(passkeyURL)
	if err != nil {
		t.Fatal(err)
	}
	holder, err := newHolder(&staffMember{ID: 1, Email: "linh@example.com"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	begin := func() (jsontext.Value, webauthn.SessionData) {
		options, state, err := party.BeginRegistration(holder)

		return begun(t, options, state, err)
	}
	created := func(device *authenticator.Authenticator, options jsontext.Value) string {
		answer, err := device.Create(options)
		if err != nil {
			t.Fatal(err)
		}

		return answer
	}
	options, state := begin()
	if party.registered(holder, state, created(laptop(t), options)) == nil {
		t.Fatal("the ceremony refused its own answer")
	}
	for name, change := range refusedAuthenticators {
		if party.registered(holder, state, created(laptop(t, change), options)) != nil {
			t.Errorf("a registration took %s", name)
		}
	}
	other, _ := begin()
	if party.registered(holder, state, created(laptop(t), other)) != nil {
		t.Error("a registration took the answer to another challenge")
	}
	assertion, err := laptop(t).Get(options, 1)
	if err != nil {
		t.Fatal(err)
	}
	for _, answer := range []string{assertion, "{}", "not JSON", ""} {
		if party.registered(holder, state, answer) != nil {
			t.Errorf("a registration took %q", answer)
		}
	}
	colleague, err := newHolder(&staffMember{ID: 2, Email: "minh@example.com"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if party.registered(colleague, state, created(laptop(t), options)) != nil {
		t.Error("a registration gave a colleague the passkey")
	}
}

func TestAnAssertionTakesOnlyTheAnswerToItsOwnCeremony(t *testing.T) {
	party, err := newRelyingParty(passkeyURL)
	if err != nil {
		t.Fatal(err)
	}
	user := &staffMember{ID: 1, Email: "linh@example.com"}
	holder, err := newHolder(user, nil)
	if err != nil {
		t.Fatal(err)
	}
	registration, registering, err := party.BeginRegistration(holder)
	options, state := begun(t, registration, registering, err)
	created, err := laptop(t).Create(options)
	if err != nil {
		t.Fatal(err)
	}
	holder.credentials = []webauthn.Credential{*party.registered(holder, state, created)}
	begin := func() (jsontext.Value, webauthn.SessionData) {
		options, state, err := party.BeginLogin(holder)

		return begun(t, options, state, err)
	}
	got := func(device *authenticator.Authenticator, options jsontext.Value, counter uint32) string {
		answer, err := device.Get(options, counter)
		if err != nil {
			t.Fatal(err)
		}

		return answer
	}

	options, state = begin()
	for name, change := range refusedAuthenticators {
		if party.asserted(holder, state, got(laptop(t, change), options, 1)) != nil {
			t.Errorf("an assertion took %s", name)
		}
	}
	other, _ := begin()
	if party.asserted(holder, state, got(laptop(t), other, 1)) != nil {
		t.Error("an assertion took the answer to another challenge")
	}
	stranger := laptop(t, func(a *authenticator.Authenticator) { a.ID = []byte("phone") })
	if party.asserted(holder, state, got(stranger, options, 1)) != nil {
		t.Error("an assertion took a passkey that the user doesn't have")
	}
	for _, answer := range []string{created, "{}", "not JSON", ""} {
		if party.asserted(holder, state, answer) != nil {
			t.Errorf("an assertion took %q", answer)
		}
	}

	// An authenticator that doesn't count stays at zero, and one that does only goes up.
	for _, step := range []struct {
		counter uint32
		passes  bool
	}{{0, true}, {0, true}, {5, true}, {5, false}, {4, false}, {0, false}, {6, true}} {
		used := party.asserted(holder, state, got(laptop(t), options, step.counter))
		if passes := used != nil; passes != step.passes {
			t.Errorf("counter %d over %d: passed %t", step.counter, holder.credentials[0].Authenticator.SignCount, passes)
		}
		if used != nil {
			holder.credentials = []webauthn.Credential{*used}
		}
	}
	without, err := newHolder(user, nil)
	if err != nil {
		t.Fatal(err)
	}
	if party.asserted(without, state, got(laptop(t), options, 7)) != nil {
		t.Error("an assertion took a passkey that the user removed")
	}
}

type subscriber struct{ staffMember }

func TestUsersOfTwoTypesWithOneIDHaveTwoHandles(t *testing.T) {
	member := staffMember{ID: 1, Email: "linh@example.com"}
	staff, err := newHolder(&member, nil)
	if err != nil {
		t.Fatal(err)
	}
	reader, err := newHolder(&subscriber{member}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if staff.handle == reader.handle {
		t.Errorf("both have %s", staff.handle)
	}
	// Written out, since a passkey keeps its handle for good.
	if got := staff.handle.String(); got != "8e4fbb44-cb50-5952-b5d4-239fa71108e2" {
		t.Errorf("the handle is %s", got)
	}
	if got := staff.formerHandle.String(); got != "dd79289b-13f6-54d7-bed4-e7fbb4494844" {
		t.Errorf("the handle of Halogen 0.5 is %s", got)
	}
}

func TestAnAssertionTakesTheHandleOfHalogen05AndNoOther(t *testing.T) {
	party, err := newRelyingParty(passkeyURL)
	if err != nil {
		t.Fatal(err)
	}
	holder, err := newHolder(&staffMember{ID: 1, Email: "linh@example.com"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	registration, registering, err := party.BeginRegistration(holder)
	options, state := begun(t, registration, registering, err)
	created, err := laptop(t).Create(options)
	if err != nil {
		t.Fatal(err)
	}
	holder.credentials = []webauthn.Credential{*party.registered(holder, state, created)}
	colleague, err := newHolder(&staffMember{ID: 2, Email: "minh@example.com"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	for name, test := range map[string]struct {
		handle []byte
		passes bool
	}{
		"none":               {nil, true},
		"the user's":         {holder.handle[:], true},
		"the user's of 0.5":  {holder.formerHandle[:], true},
		"a colleague's":      {colleague.handle[:], false},
		"a colleague's, 0.5": {colleague.formerHandle[:], false},
	} {
		assertion, asserting, err := party.BeginLogin(holder)
		options, state := begun(t, assertion, asserting, err)
		answer, err := laptop(t, func(a *authenticator.Authenticator) { a.UserHandle = test.handle }).Get(options, 0)
		if err != nil {
			t.Fatal(err)
		}
		if passes := party.asserted(holder, state, answer) != nil; passes != test.passes {
			t.Errorf("%s: passed %t", name, passes)
		}
	}
}

func TestACeremonysStateGoesToOneRequestWithinFiveMinutes(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}).Freeze()
	ctx := client.Context()
	challenge := accountsession.Challenge{User: &staffMember{ID: 1}, Panel: "/admin", Session: "this browser"}
	start := func() {
		t.Helper()
		options, err := startCeremony(ctx, stateKey(assertionState, challenge), map[string]string{"challenge": "asked"}, &webauthn.SessionData{Challenge: "asked"})
		if err != nil || !strings.Contains(string(options), "asked") {
			t.Fatalf("the ceremony started with %s: %v", options, err)
		}
	}
	take := func(name string, challenge accountsession.Challenge) bool {
		state, found, err := takeCeremony(ctx, stateKey(name, challenge))
		if err != nil || found != (state.Challenge == "asked") {
			t.Errorf("took %+v: %v", state, err)
		}

		return found
	}

	start()
	for _, elsewhere := range []accountsession.Challenge{
		{User: challenge.User, Panel: "/admin", Session: "another browser"},
		{User: challenge.User, Panel: "/write", Session: "this browser"},
		{User: &staffMember{ID: 2}, Panel: "/admin", Session: "this browser"},
	} {
		if take(assertionState, elsewhere) {
			t.Errorf("%+v took another's ceremony", elsewhere)
		}
	}
	if take(registrationState, challenge) {
		t.Error("a registration took an assertion's ceremony")
	}
	var taken atomic.Int32
	var requests sync.WaitGroup
	for range 8 {
		requests.Go(func() {
			if take(assertionState, challenge) {
				taken.Add(1)
			}
		})
	}
	requests.Wait()
	if taken.Load() != 1 {
		t.Errorf("%d requests took one ceremony", taken.Load())
	}

	start()
	client.Travel(5*time.Minute + time.Second)
	if take(assertionState, challenge) {
		t.Error("a ceremony outlived its five minutes")
	}
}

func TestPasskeysNeedADomain(t *testing.T) {
	for url, works := range map[string]bool{
		"https://example.com": true, "https://Example.com:8443": true, "http://localhost:8000": true,
		"http://127.0.0.1:8000": false, "http://[::1]": false, "https://shop": false, "": false, "example.com": false,
	} {
		if err := CheckPasskeyURL(url); (err == nil) != works || (err != nil && !strings.Contains(err.Error(), "APP_URL")) {
			t.Errorf("passkeys at %q: %v", url, err)
		}
	}
}

func TestAProfileListsPasskeysByTheirInstants(t *testing.T) {
	at := time.Date(2026, 12, 16, 9, 30, 0, 0, time.FixedZone("Hanoi", 7*60*60))
	shown := registeredPasskeys([]accounts.Passkey{
		{ID: "6c6170746f70", Name: "Work laptop", CreatedAt: at},
		{ID: "70686f6e65", Name: "Phone", CreatedAt: at, LastUsedAt: new(at.Add(time.Hour))},
	})
	want := []schema.RegisteredPasskey{
		{ID: "6c6170746f70", Name: "Work laptop", CreatedAt: "2026-12-16T02:30:00Z"},
		{ID: "70686f6e65", Name: "Phone", CreatedAt: "2026-12-16T02:30:00Z", LastUsedAt: new("2026-12-16T03:30:00Z")},
	}
	if !reflect.DeepEqual(shown, want) {
		t.Errorf("listed %+v", shown)
	}
	if none := registeredPasskeys(nil); none == nil || len(none) != 0 {
		t.Errorf("no passkeys list as %#v", none)
	}
}
