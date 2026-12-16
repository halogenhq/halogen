package httpapi

import (
	"encoding/json/jsontext"
	"errors"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/rate"
	"go.laravel.com/web"
)

// What a failure's own answer said that a problem document leaves out: its body's type and length, and what would send
// a script elsewhere or keep state for it.
var dropped = []string{"Content-Type", "Content-Length", "Location", "Refresh", "Set-Cookie"}

// Of returns the problem of a failed answer: its status, or the cause's own for an answer that didn't fail, with the
// message that the framework would show of the cause where it says more than the status. An invalid input names each
// member that failed.
func Of(r *web.Request, cause error, status int) Problem {
	if invalid, ok := errors.AsType[*web.InputError](cause); ok {
		return Invalid(invalid)
	}
	if _, ok := errors.AsType[*rate.TooManyAttemptsError](cause); ok {
		status = http.StatusTooManyRequests
	} else if status < http.StatusBadRequest {
		status = web.StatusOf(cause)
	}
	problem := New(status, "")
	message := web.PublicMessage(r, cause)
	if message != problem.Title && message != web.PublicMessage(r, &web.Error{Status: status}) {
		problem.Detail = message
	}

	return problem
}

// Invalid returns the 422 of an invalid input, with the first message of each member that failed.
func Invalid(invalid *web.InputError) Problem {
	problem := New(http.StatusUnprocessableEntity, invalid.Error())
	for _, field := range invalid.Fields {
		if len(field.Messages) > 0 {
			problem.Errors = append(problem.Errors, Error{Detail: field.Messages[0], Pointer: Pointer(field.Field)})
		}
	}

	return problem
}

// InvalidQuery returns the 422 of a query string that names what the records don't have. No JSON Pointer locates a
// query string (RFC 6901), so each failure's detail names its parameter.
func InvalidQuery(invalid *web.InputError) Problem {
	problem := New(http.StatusUnprocessableEntity, invalid.Error())
	for _, field := range invalid.Fields {
		parameter := field.Field
		if name, ok := strings.CutPrefix(parameter, "filters."); ok {
			parameter = "filter[" + name + "]"
		}
		for _, message := range field.Messages {
			problem.Errors = append(problem.Errors, Error{Detail: "`" + parameter + "`: " + message})
		}
	}

	return problem
}

// PreconditionFailed returns the 412 of a write over a version that changed, with the record as it is now and its
// entity tag.
func PreconditionFailed(record jsontext.Value, etag string) *web.Response {
	problem := New(http.StatusPreconditionFailed, "The record changed since the version that `If-Match` names, so nothing was written: read it as it is now, then send its `ETag` again.")
	problem.Record = record
	header := http.Header{}
	if etag != "" {
		header.Set("ETag", etag)
	}

	return Respond(problem, header)
}

// PreconditionRequired is the 428 of a write that names no version of a record that has one (RFC 6585, section 3).
func PreconditionRequired() error {
	return &web.Error{Status: http.StatusPreconditionRequired, Message: "Send the record's `ETag`, as reading it answers it, in `If-Match`, so that the write can't overwrite a change you haven't read."}
}

// Respond answers problem, with the headers of header that a problem document keeps.
func Respond(problem Problem, header http.Header) *web.Response {
	res := web.JSON(problem).WithStatus(problem.Status)
	for name, values := range header {
		if !slices.Contains(dropped, http.CanonicalHeaderKey(name)) {
			for _, value := range values {
				res.Header.Add(name, value)
			}
		}
	}
	res.Header.Set("Content-Type", ContentType)

	return res
}

// Problems answers every failure under it with its problem document, whatever the request accepts, in place of the
// page or the JSON that the framework would render.
func Problems(r *web.Request, next web.Next) *web.Response {
	res := next(r)
	cause := res.Cause()
	if cause == nil {
		return res
	}

	return Respond(Of(r, cause, res.Status), res.Header)
}
