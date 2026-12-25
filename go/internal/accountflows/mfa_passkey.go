package accountflows

import (
	"bytes"
	"context"
	"database/sql"
	"encoding/hex"
	"encoding/json"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"net/url"
	"reflect"
	"slices"
	"strings"
	"time"

	"github.com/go-webauthn/webauthn/protocol"
	"github.com/go-webauthn/webauthn/webauthn"
	"github.com/google/uuid"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/schema"
)

const (
	registrationState = "halogen.passkey.registration"
	assertionState    = "halogen.passkey.authentication"
	loginState        = "halogen.passkey.login"
	// WebAuthn recommends five minutes.
	ceremonyExpiry = 5 * time.Minute
)

// The namespace of the users' handles. A passkey signs its user in only while theirs stays the same.
var userHandles = uuid.MustParse("6a7c1f0e-4d2b-5e83-9c41-0b6f2d8a73e5")

type passkeyFactor struct{ m *MultiFactor }

func (passkeyFactor) ID() string                   { return "passkey" }
func (passkeyFactor) Label(context.Context) string { return "" }

func (f passkeyFactor) IsEnabled(user auth.Authenticatable) bool { return len(f.m.passkeys(user)) > 0 }

func (passkeyFactor) Input() schema.MultiFactorChallengeInput {
	return schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypePasskey}
}

func (f passkeyFactor) Prepare(ctx context.Context, challenge accountsession.Challenge) (accountsession.Prepared, error) {
	options, err := f.m.startAssertion(ctx, challenge)

	return accountsession.Prepared{PasskeyOptions: options}, err
}

func (f passkeyFactor) Verify(ctx context.Context, challenge accountsession.Challenge, answer string) (bool, error) {
	return f.m.finishAssertion(ctx, challenge, answer)
}

// StartPasskey starts registering a passkey of the challenge's user: it
// returns the options that the browser passes to
// navigator.credentials.create, which exclude the passkeys they have.
func (m *MultiFactor) StartPasskey(ctx context.Context, challenge accountsession.Challenge) (jsontext.Value, error) {
	party, err := newRelyingParty(config.From(ctx).App.URL)
	if err != nil {
		return nil, err
	}
	holder, err := newHolder(challenge.User, m.passkeys(challenge.User))
	if err != nil {
		return nil, err
	}
	options, state, err := party.BeginRegistration(holder, webauthn.WithExclusions(webauthn.Credentials(holder.credentials).CredentialDescriptors()))
	if err != nil {
		return nil, err
	}

	return startCeremony(ctx, stateKey(registrationState, challenge), options, state)
}

// FinishPasskey saves the passkey whose credential the browser returned, in
// JSON, under name. It reports whether it did: a ceremony that expired, ran
// in another browser or doesn't verify saves nothing, and neither does a
// passkey that the user has.
func (m *MultiFactor) FinishPasskey(ctx context.Context, challenge accountsession.Challenge, name, credential string) (bool, error) {
	state, found, err := takeCeremony(ctx, stateKey(registrationState, challenge))
	if err != nil || !found {
		return false, err
	}
	party, err := newRelyingParty(config.From(ctx).App.URL)
	if err != nil {
		return false, err
	}
	holder, err := newHolder(challenge.User, nil)
	if err != nil {
		return false, err
	}
	registered := party.registered(holder, state, credential)
	if registered == nil {
		return false, nil
	}
	stored, err := json.Marshal(registered)
	if err != nil {
		return false, err
	}
	passkey := accounts.Passkey{ID: hex.EncodeToString(registered.ID), Name: name, CreatedAt: date.Now(ctx), Credential: stored}

	return m.changePasskeys(ctx, challenge.User, func(passkeys []accounts.Passkey) ([]accounts.Passkey, bool, error) {
		if slices.ContainsFunc(passkeys, func(known accounts.Passkey) bool { return known.ID == passkey.ID }) {
			return nil, false, nil
		}

		return append(passkeys, passkey), true, nil
	})
}

// RemovePasskey removes the user's passkey whose ID is id, and reports
// whether they had it.
func (m *MultiFactor) RemovePasskey(ctx context.Context, user auth.Authenticatable, id string) (bool, error) {
	return m.changePasskeys(ctx, user, func(passkeys []accounts.Passkey) ([]accounts.Passkey, bool, error) {
		kept := slices.DeleteFunc(slices.Clone(passkeys), func(passkey accounts.Passkey) bool { return passkey.ID == id })

		return kept, len(kept) < len(passkeys), nil
	})
}

func (m *MultiFactor) startAssertion(ctx context.Context, challenge accountsession.Challenge) (jsontext.Value, error) {
	party, err := newRelyingParty(config.From(ctx).App.URL)
	if err != nil {
		return nil, err
	}
	holder, err := newHolder(challenge.User, m.passkeys(challenge.User))
	if err != nil {
		return nil, err
	}
	options, state, err := party.BeginLogin(holder)
	if err != nil {
		return nil, err
	}

	return startCeremony(ctx, stateKey(assertionState, challenge), options, state)
}

// The assertion is checked against the passkeys of the locked row, so that of two with one counter, one passes.
func (m *MultiFactor) finishAssertion(ctx context.Context, challenge accountsession.Challenge, assertion string) (bool, error) {
	state, found, err := takeCeremony(ctx, stateKey(assertionState, challenge))
	if err != nil || !found {
		return false, err
	}
	party, err := newRelyingParty(config.From(ctx).App.URL)
	if err != nil {
		return false, err
	}

	return m.changePasskeys(ctx, challenge.User, func(passkeys []accounts.Passkey) ([]accounts.Passkey, bool, error) {
		holder, err := newHolder(challenge.User, passkeys)
		if err != nil {
			return nil, false, err
		}
		used := party.asserted(holder, state, assertion)
		if used == nil {
			return nil, false, nil
		}
		at := slices.IndexFunc(holder.credentials, func(credential webauthn.Credential) bool { return bytes.Equal(credential.ID, used.ID) })
		if passkeys[at].Credential, err = json.Marshal(used); err != nil {
			return nil, false, err
		}
		passkeys[at].LastUsedAt = new(date.Now(ctx))

		return passkeys, true, nil
	})
}

// StartPasskeyLogin starts the passkey sign-in of the browser whose session
// is session on the panel: it returns the options that the browser passes to
// navigator.credentials.get, which let the device offer any passkey of the
// application, in the login field's autofill too.
func (m *MultiFactor) StartPasskeyLogin(ctx context.Context, panel, session string) (jsontext.Value, error) {
	party, err := newRelyingParty(config.From(ctx).App.URL)
	if err != nil {
		return nil, err
	}
	options, state, err := party.BeginDiscoverableMediatedLogin(protocol.MediationConditional)
	if err != nil {
		return nil, err
	}

	return startCeremony(ctx, names.CacheKey(loginState, panel, session), options, state)
}

// FinishPasskeyLogin finishes the session's passkey sign-in with assertion,
// the JSON of the browser's credential: the user whose passkey answered,
// with its counter and last use saved. It returns nil when the ceremony
// expired or ran in another session, the assertion doesn't verify, or no user
// holds the passkey.
func (m *MultiFactor) FinishPasskeyLogin(ctx context.Context, panel, session, assertion string) (auth.Authenticatable, error) {
	state, found, err := takeCeremony(ctx, names.CacheKey(loginState, panel, session))
	if err != nil || !found {
		return nil, err
	}
	parsed, err := protocol.ParseCredentialRequestResponseBytes([]byte(assertion))
	if err != nil {
		return nil, nil
	}
	party, err := newRelyingParty(config.From(ctx).App.URL)
	if err != nil {
		return nil, err
	}
	var user auth.Authenticatable
	var failed error
	holderOf := func(rawID, handle []byte) (webauthn.User, error) {
		user, failed = m.passkeyHolder(ctx, rawID)
		if user == nil {
			return nil, errNoPasskeyHolder
		}
		holder, err := newHolder(user, m.passkeys(user))
		if err != nil {
			failed = err
			return nil, errNoPasskeyHolder
		}
		if bytes.Equal(holder.formerHandle[:], handle) {
			holder.handle = holder.formerHandle
		}
		if !bytes.Equal(holder.handle[:], handle) {
			return nil, errNoPasskeyHolder
		}

		return holder, nil
	}
	_, used, err := party.ValidatePasskeyLogin(holderOf, state, parsed)
	if failed != nil {
		return nil, failed
	}
	if err != nil || used.Authenticator.CloneWarning {
		return nil, nil
	}
	saved, err := m.changePasskeys(ctx, user, func(passkeys []accounts.Passkey) ([]accounts.Passkey, bool, error) {
		at := slices.IndexFunc(passkeys, func(passkey accounts.Passkey) bool { return passkey.ID == hex.EncodeToString(used.ID) })
		if at < 0 {
			return nil, false, nil
		}
		stored, err := json.Marshal(used)
		if err != nil {
			return nil, false, err
		}
		passkeys[at].Credential = stored
		passkeys[at].LastUsedAt = new(date.Now(ctx))

		return passkeys, true, nil
	})
	if err != nil || !saved {
		return nil, err
	}

	return user, nil
}

var errNoPasskeyHolder = errors.New("no user holds the passkey")

// The user whose passkeys hold the credential rawID, found in their JSON column.
func (m *MultiFactor) passkeyHolder(ctx context.Context, rawID []byte) (auth.Authenticatable, error) {
	condition, arg := dialect.ArrayHolds(db.From(ctx).Dialect(), passkeysColumn, "id", hex.EncodeToString(rawID))
	found, err := m.users.Rows().WhereRaw(condition, arg).First(ctx)
	if errors.Is(err, sql.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}

	return found.(auth.Authenticatable), nil
}

func (m *MultiFactor) passkeys(user auth.Authenticatable) []accounts.Passkey {
	if m.settings.Passkeys {
		v := reflect.ValueOf(user).Elem().FieldByIndex(m.fields[passkeysColumn]).Interface().(*db.JSON[[]accounts.Passkey])
		if v != nil {
			return v.V
		}
	}

	return nil
}

// Two requests that change the user's passkeys take turns on their row.
func (m *MultiFactor) changePasskeys(ctx context.Context, user auth.Authenticatable, change func(passkeys []accounts.Passkey) ([]accounts.Passkey, bool, error)) (bool, error) {
	var changed bool
	err := db.Transaction(ctx, func(ctx context.Context) error {
		current, err := m.row(user).LockForUpdate().First(ctx)
		if err != nil {
			return err
		}
		passkeys, ok, err := change(m.passkeys(current.(auth.Authenticatable)))
		if err != nil || !ok {
			return err
		}
		_, err = m.row(user).Update(ctx, db.Values{passkeysColumn: db.NewJSON(passkeys)})
		changed = err == nil

		return err
	})

	return changed && err == nil, err
}

func registeredPasskeys(passkeys []accounts.Passkey) []schema.RegisteredPasskey {
	registered := make([]schema.RegisteredPasskey, len(passkeys))
	for i, passkey := range passkeys {
		registered[i] = schema.RegisteredPasskey{ID: passkey.ID, Name: passkey.Name, CreatedAt: passkey.CreatedAt.UTC().Format(time.RFC3339Nano)}
		if passkey.LastUsedAt != nil {
			registered[i].LastUsedAt = new(passkey.LastUsedAt.UTC().Format(time.RFC3339Nano))
		}
	}

	return registered
}

func startCeremony(ctx context.Context, key string, options any, state *webauthn.SessionData) (jsontext.Value, error) {
	stored, err := json.Marshal(state)
	if err != nil {
		return nil, err
	}
	if err := cache.Put(ctx, key, jsontext.Value(stored), ceremonyExpiry); err != nil {
		return nil, err
	}

	return json.Marshal(options)
}

// A ceremony's state goes to one request, whether it then passes or not.
func takeCeremony(ctx context.Context, key string) (webauthn.SessionData, bool, error) {
	var stored jsontext.Value
	var found bool
	err := turn.Run(ctx, key+":lock", 10*time.Second, 10*time.Second, func(ctx context.Context) error {
		var err error
		stored, found, err = cache.Pull[jsontext.Value](ctx, key)

		return err
	})
	var state webauthn.SessionData
	if err != nil || !found {
		return state, false, err
	}

	return state, true, json.Unmarshal(stored, &state)
}

// CheckPasskeyURL reports why passkeys can't work at appURL, the
// application's URL.
func CheckPasskeyURL(appURL string) error {
	_, err := newRelyingParty(appURL)

	return err
}

type relyingParty struct{ *webauthn.WebAuthn }

func newRelyingParty(appURL string) (relyingParty, error) {
	root, err := url.Parse(appURL)
	if err != nil {
		return relyingParty{}, err
	}
	id := strings.ToLower(root.Hostname())
	if err := protocol.ValidateRPID(id); err != nil {
		return relyingParty{}, fmt.Errorf("passkeys need an application URL whose host is a domain, such as https://example.com or http://localhost, but APP_URL is %q: %w", appURL, err)
	}
	party, err := webauthn.New(&webauthn.Config{
		RPID: id, RPDisplayName: id, RPOrigins: []string{root.Scheme + "://" + root.Host},
		AttestationPreference: protocol.PreferNoAttestation,
		AuthenticatorSelection: protocol.AuthenticatorSelection{
			// The authenticator keeps the passkey, so that it signs its user in from the login page.
			ResidentKey:        protocol.ResidentKeyRequirementRequired,
			RequireResidentKey: protocol.ResidentKeyRequired(),
			UserVerification:   protocol.VerificationRequired,
		},
	})

	return relyingParty{party}, err
}

// The credential that the browser's answer registers, or nil when it doesn't verify.
func (p relyingParty) registered(holder passkeyHolder, state webauthn.SessionData, answer string) *webauthn.Credential {
	parsed, err := protocol.ParseCredentialCreationResponseBytes([]byte(answer))
	if err != nil {
		return nil
	}
	credential, err := p.CreateCredential(holder, state, parsed)
	if err != nil {
		return nil
	}

	return credential
}

// The holder's credential as the browser's answer used it, or nil when it doesn't verify. A counter that didn't grow is
// a copied authenticator's.
func (p relyingParty) asserted(holder passkeyHolder, state webauthn.SessionData, answer string) *webauthn.Credential {
	parsed, err := protocol.ParseCredentialRequestResponseBytes([]byte(answer))
	if err != nil {
		return nil
	}
	// The library compares it with the ceremony's, the user's current handle.
	if bytes.Equal(parsed.Response.UserHandle, holder.formerHandle[:]) {
		parsed.Response.UserHandle = holder.WebAuthnID()
	}
	credential, err := p.ValidateLogin(holder, state, parsed)
	if err != nil || credential.Authenticator.CloneWarning {
		return nil
	}

	return credential
}

type passkeyHolder struct {
	// An authenticator keeps one passkey for each handle, so users of two types with the same ID need two.
	handle uuid.UUID
	// The handle that Halogen 0.5 gave the user's passkeys, the hash of their ID alone.
	formerHandle uuid.UUID
	name         string
	credentials  []webauthn.Credential
}

func newHolder(user auth.Authenticatable, passkeys []accounts.Passkey) (passkeyHolder, error) {
	holder := passkeyHolder{
		handle:       uuid.NewSHA1(userHandles, []byte(bind.TableOf(reflect.TypeOf(user).Elem())+"\x00"+user.AuthIdentifier())),
		formerHandle: uuid.NewSHA1(userHandles, []byte(user.AuthIdentifier())),
		name:         AccountName(user), credentials: make([]webauthn.Credential, len(passkeys)),
	}
	for i, passkey := range passkeys {
		if err := json.Unmarshal(passkey.Credential, &holder.credentials[i]); err != nil {
			return holder, fmt.Errorf("the credential of the passkey %s doesn't read: %w", passkey.ID, err)
		}
	}

	return holder, nil
}

func (h passkeyHolder) WebAuthnID() []byte                         { return h.handle[:] }
func (h passkeyHolder) WebAuthnName() string                       { return h.name }
func (h passkeyHolder) WebAuthnDisplayName() string                { return h.name }
func (h passkeyHolder) WebAuthnCredentials() []webauthn.Credential { return h.credentials }
