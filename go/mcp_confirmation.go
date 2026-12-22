package halogen

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/jsontext"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/mcpwire"
)

const confirmationLifetime = 5 * time.Minute

// The name of the question, and of its form's one field.
const confirmField = "confirm"

// askedConfirmation is what the client carries between the call that asks the user and the one that brings the answer,
// sealed: it binds the answer to the same call of the same caller, and its ID makes it good for one.
type askedConfirmation struct {
	ID         string    `json:"id"`
	Workplace  string    `json:"workplace"`
	User       string    `json:"user"`
	Credential string    `json:"credential"`
	Tool       string    `json:"tool"`
	Digest     string    `json:"digest"`
	InPanel    bool      `json:"inPanel"`
	Expires    time.Time `json:"expires"`
	// Holds is whether the cache holds what the question was about, which 0.5.0 didn't.
	Holds bool `json:"holds"`
}

func (s *mcpServer) confirmationOf(r *web.Request, call mcpwire.Call) (askedConfirmation, error) {
	digest, err := digestOf(call.Arguments)

	return askedConfirmation{
		Workplace: originOf(r, s.panel, "").workplace(), User: auth.ID(r), Credential: s.caller.credential,
		Tool: call.Tool, Digest: digest,
	}, err
}

// digestOf is the same for the same arguments in another order.
func digestOf(arguments jsontext.Value) (string, error) {
	canonical := slices.Clone(arguments)
	if len(canonical) == 0 {
		canonical = jsontext.Value("{}")
	}
	// Two integers past a float's precision are two keys.
	if err := canonical.Canonicalize(jsontext.CanonicalizeRawInts(false)); err != nil {
		return "", err
	}
	sum := sha256.Sum256(canonical)

	return hex.EncodeToString(sum[:]), nil
}

// binds reports whether asked is what an earlier question gave for the same call, and still holds.
func (s *mcpServer) binds(r *web.Request, call mcpwire.Call, asked askedConfirmation) (bool, error) {
	expected, err := s.confirmationOf(r, call)
	expected.ID, expected.InPanel, expected.Expires, expected.Holds = asked.ID, asked.InPanel, asked.Expires, asked.Holds

	return asked.ID != "" && asked == expected && asked.Expires.After(date.Now(r)), err
}

// askedArgumentsKey is where the cache holds the arguments of the question whose ID is id, with the keys and the version
// of the records that it was about. They may be larger than what a client may send back.
func askedArgumentsKey(id string) string { return "halogen.mcp.confirmation:" + id + ":arguments" }

// argumentsOf are the arguments that a call runs on: those of its question once the user has answered it, since the
// records that a selection matches, and what they hold, may have changed since. confirmed decides on the answer.
func (s *mcpServer) argumentsOf(r *web.Request, call mcpwire.Call) (jsontext.Value, error) {
	if call.State == "" {
		return call.Arguments, nil
	}
	asked, err := crypt.Decrypt[askedConfirmation](r, call.State)
	if err != nil {
		return call.Arguments, nil
	}
	binds, err := s.binds(r, call, asked)
	if err != nil || !binds || !asked.Holds {
		return call.Arguments, err
	}
	held, ok, err := cache.Get[string](r, askedArgumentsKey(asked.ID))
	if err != nil || !ok {
		return call.Arguments, err
	}

	return jsontext.Value(held), nil
}

// confirmed reports whether the user accepted this call, which no later call can say again. It is false for a call that
// brings no answer, so that the tool asks for one.
func (s *mcpServer) confirmed(r *web.Request, call mcpwire.Call) (bool, error) {
	if call.State == "" {
		return false, nil
	}
	invalid := newToolError("invalid_confirmation", "The confirmation is invalid, has expired, was used before or belongs to another call: call the tool again without it.")
	asked, err := crypt.Decrypt[askedConfirmation](r, call.State)
	if err != nil {
		return false, invalid
	}
	binds, err := s.binds(r, call, asked)
	if err != nil {
		return false, err
	}
	if !binds {
		return false, invalid
	}
	answer, ok := call.Answers[confirmField]
	switch {
	case !ok:
		return false, nil
	case answer.Accepted && asked.InPanel:
		return false, newToolError("confirm_in_panel", "The user confirms and runs this in the admin panel, which the link opened: it doesn't run from here.")
	case !answer.Accepted || answer.Content[confirmField] != true:
		return false, newToolError("cancelled", "Cancelled by the user: nothing ran.")
	case !asked.Holds:
		return false, nil
	}
	if held, err := cache.Has(r, askedArgumentsKey(asked.ID)); err != nil {
		return false, err
	} else if !held {
		return false, invalid
	}
	first, err := cache.Add(r, "halogen.mcp.confirmation:"+asked.ID, true, confirmationLifetime)
	if err != nil {
		return false, err
	}
	if !first {
		return false, invalid
	}

	return true, nil
}

// ask has the client ask its user to approve the call: by a form, or by the panel's own modal for a client that takes
// none.
func (s *mcpServer) ask(r *web.Request, call mcpwire.Call, asks proposal) (mcpwire.Result, error) {
	refused := func(why string) (mcpwire.Result, error) {
		return mcpwire.Result{}, newToolError("confirmation_unavailable", "This call needs the user's confirmation, %s", why)
	}
	question := &mcpwire.Question{ID: confirmField, Message: asks.message}
	switch {
	case !call.TakesQuestions:
		return refused("which a client asks for from MCP 2026-07-28 on: ask the user to run it in the admin panel, or to update the client.")
	case call.Elicitation == mcpwire.ElicitsForms:
		question.Schema = map[string]any{
			"type":       "object",
			"properties": map[string]any{confirmField: map[string]any{"type": "boolean", "title": s.panel.trans(r, "mcp.confirmation.field", nil)}},
			"required":   []string{confirmField},
		}
	case call.Elicitation == mcpwire.ElicitsURLs && asks.page != "":
		question.URL = asks.page
		question.Message = s.panel.trans(r, "mcp.confirmation.in_panel", map[string]string{"message": asks.message})
	case call.Elicitation == mcpwire.ElicitsURLs:
		return refused("which the admin panel has no page to ask for and this client takes no form for: ask the user to run it in the panel.")
	default:
		return refused("and this client declares no elicitation to ask for it: ask the user to run it in the admin panel.")
	}
	asked, err := s.confirmationOf(r, call)
	if err != nil {
		return mcpwire.Result{}, err
	}
	asked.ID, asked.InPanel, asked.Expires = str.ULID(), question.URL != "", date.Now(r).Add(confirmationLifetime)
	asked.Holds = true
	if err := cache.Put(r, askedArgumentsKey(asked.ID), string(frozenArguments(call.Arguments, asks)), confirmationLifetime); err != nil {
		return mcpwire.Result{}, err
	}
	if question.State, err = crypt.Encrypt(r, asked); err != nil {
		return mcpwire.Result{}, err
	}

	return mcpwire.Result{Question: question}, nil
}
