package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"math"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
)

// toolError is an error that a tool answers rather than the protocol: its code, its message, and what else the model
// needs to correct itself.
type toolError struct {
	code, message string
	details       map[string]any
}

func newToolError(code, format string, values ...any) *toolError {
	return &toolError{code: code, message: fmt.Sprintf(format, values...)}
}

func (e *toolError) with(name string, value any) *toolError {
	if e.details == nil {
		e.details = map[string]any{}
	}
	e.details[name] = value

	return e
}

func (e *toolError) Error() string { return e.message }

func (e *toolError) saying(more string) *toolError {
	return &toolError{code: e.code, message: e.message + more, details: e.details}
}

// namesValue reports whether the error is about a value that the resource's description tells the schema of, which a
// cursor's and a version's isn't.
func (e *toolError) namesValue() bool {
	fields, _ := e.details["fields"].(map[string][]string)
	for name := range fields {
		if name != "cursor" && name != "version" {
			return true
		}
	}

	return false
}

// The values that a refusal names, over which a program reads them in the resource's description.
const mostOfferedValues = 20

// offered is what a refusal says that it takes instead.
func offered(kind string, names []string) string {
	if len(names) == 0 {
		return " There are no " + kind + "."
	}

	return " The " + kind + " are `" + strings.Join(names, "`, `") + "`."
}

// json is the error as a program reads it: its code, its message and its details beside them.
func (e *toolError) json() (jsontext.Value, error) {
	return json.Marshal(struct {
		Error   string         `json:"error"`
		Message string         `json:"message"`
		Details map[string]any `json:",embed"`
	}{e.code, e.message, e.details}, json.Deterministic(true))
}

// missingScope is a call that the credential's grant doesn't reach.
type missingScope struct{ scope ai.ResourceScope }

func (e *missingScope) Error() string {
	return fmt.Sprintf("The credential lacks the scope `%s`: ask the user to grant it.", e.scope)
}

func toolErrorOf(r *web.Request, err error) (*toolError, bool) {
	if own, ok := errors.AsType[*toolError](err); ok {
		return own, true
	}
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		seconds := max(int64(math.Ceil(tooMany.RetryAfter.Seconds())), 1)
		return newToolError("rate_limited", "Too many calls: try again in %d seconds.", seconds).with("retryAfter", seconds), true
	}
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		return invalidInput(invalid), true
	}
	code := ""
	switch web.StatusOf(err) {
	case http.StatusNotFound:
		return newToolError("not_found", "No such record, or none that you may read."), true
	case http.StatusPaymentRequired:
		code = "subscription_required"
	case http.StatusForbidden:
		code = "forbidden"
	case http.StatusNotAcceptable:
		code = "unsupported"
	case http.StatusConflict:
		code = "refused"
		if isStale(err) {
			code = "stale"
		}
	case http.StatusGone:
		code = "expired_cursor"
	case http.StatusLocked:
		code = "password_confirmation_required"
	case http.StatusUnprocessableEntity:
		code = "invalid"
	case http.StatusTooManyRequests:
		code = "rate_limited"
	default:
		return nil, false
	}

	return newToolError(code, "%s", web.PublicMessage(r, err)), true
}

func isStale(err error) bool {
	_, changed := errors.AsType[*changedVersion](err)
	_, stale := errors.AsType[*StaleRecordError](err)

	return changed || stale
}

func invalidInput(invalid *web.InputError) *toolError {
	fields := map[string][]string{}
	var names []string
	for _, field := range invalid.Fields {
		if _, ok := fields[field.Field]; !ok {
			names = append(names, field.Field)
		}
		fields[field.Field] = append(fields[field.Field], field.Messages...)
	}

	return newToolError("invalid", "The input isn't valid: %s.", strings.Join(names, ", ")).with("fields", fields)
}

// refusesWhole names the argument that an invalid input is about, where the refusal is of the input as a whole.
func refusesWhole(argument string, err error) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		return err
	}
	named := slices.Clone(invalid.Fields)
	for i := range named {
		if named[i].Field == "" {
			named[i].Field = argument
		}
	}

	return &web.InputError{Fields: named}
}
