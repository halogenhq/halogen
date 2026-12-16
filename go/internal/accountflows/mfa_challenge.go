package accountflows

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"errors"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/schema"
)

// Asked is what a page that asks for a second factor shows.
type Asked struct {
	// Provider is the ID of the provider that the page asks for, or ""
	// when the user has none.
	Provider string
	// Providers is the user's active providers, in the panel's order.
	Providers []schema.MultiFactorChallengeProvider
	// CodeSent is whether the provider sends its codes, so that the page
	// offers a new one.
	CodeSent bool
	// PasskeyOptions is the options of the ceremony that the page started.
	PasskeyOptions jsontext.Value
}

// ChallengeOf returns the challenge of user in this browser, on the panel
// at the path panel.
func ChallengeOf(r *web.Request, panel string, user auth.Authenticatable) accountsession.Challenge {
	return accountsession.Challenge{User: user, Panel: panel, Session: r.Session().ID()}
}

// Ask gets the provider that the request's query names ready, or the user's
// first, and returns what the page shows. A code goes out as the page first
// opens on its provider, and a passkey's ceremony starts on each visit, but
// nothing does either on a prefetch. trans names the built-in providers.
func (m *MultiFactor) Ask(r *web.Request, panel string, user auth.Authenticatable, trans func(ctx context.Context, key string, replace map[string]string) string) (Asked, error) {
	asked := Asked{Providers: []schema.MultiFactorChallengeProvider{}}
	requested := r.URL.Query().Get("provider")
	for _, factor := range m.factors {
		if !factor.IsEnabled(user) {
			continue
		}
		offered := schema.MultiFactorChallengeProvider{ID: factor.ID(), Label: factor.Label(r), Input: factor.Input()}
		if offered.Label == "" {
			offered.Label = trans(r, "auth.multi_factor."+offered.ID+".label", nil)
		}
		asked.Providers = append(asked.Providers, offered)
		if asked.Provider == "" || offered.ID == requested {
			asked.Provider = offered.ID
		}
	}
	factor := m.factor(asked.Provider)
	if factor == nil {
		return asked, nil
	}
	var prepared bool
	asked.CodeSent, prepared = wasPrepared(r, user, asked.Provider)
	takesPasskey := factor.Input().Type == schema.MultiFactorChallengeInputTypePasskey
	if r.IsPrefetch() || (prepared && !takesPasskey) {
		return asked, nil
	}
	ready, err := factor.Prepare(r, ChallengeOf(r, panel, user))
	_, limited := errors.AsType[*rate.TooManyAttemptsError](err)
	if err != nil && (takesPasskey || !limited) {
		return asked, err
	}
	if takesPasskey {
		asked.PasskeyOptions = ready.PasskeyOptions
		return asked, nil
	}
	asked.CodeSent = limited || ready.CodeSent
	markPrepared(r, user, asked.Provider, asked.CodeSent)

	return asked, nil
}

// SendCode sends the user a code of the provider whose ID is id. It reports
// whether the provider sends codes.
func (m *MultiFactor) SendCode(r *web.Request, panel string, user auth.Authenticatable, id string) (bool, error) {
	factor := m.factor(id)
	if factor == nil || factor.Input().Type != schema.MultiFactorChallengeInputTypeCode {
		return false, nil
	}
	ready, err := factor.Prepare(r, ChallengeOf(r, panel, user))
	if err != nil || !ready.CodeSent {
		return false, err
	}
	markPrepared(r, user, id, true)

	return true, nil
}

// Verify spends answer on the challenge of the user's provider whose ID is
// id, or of their first without one, and reports whether it passed.
func (m *MultiFactor) Verify(r *web.Request, panel string, user auth.Authenticatable, id, answer string) (bool, error) {
	enabled := m.Enabled(user)
	if answer == "" || len(enabled) == 0 {
		return false, nil
	}
	id = cmp.Or(id, enabled[0])
	if !slices.Contains(enabled, id) {
		return false, nil
	}

	return m.factor(id).Verify(r, ChallengeOf(r, panel, user), answer)
}
