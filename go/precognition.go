package halogen

import (
	"context"
	"errors"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/middleware"
	"go.laravel.com/validation"
	"go.laravel.com/web"
)

// precognitionThrottle bounds a user's precognitive requests, which a form
// sends as the user fills it in, to sixty a minute under their own counter.
var precognitionThrottle = middleware.ThrottlePerMinute(60).WithBucket("halogen.precognition")

// precognition is a precognitive request, Precognition: true, which
// validates a form's input and writes nothing, as Laravel's Precognition
// does: of the fields that its Precognition-Validate-Only header names, or
// every field without one.
type precognition struct {
	only  []string
	named bool
}

// precognitionKey is the context key of a precognitive request.
type precognitionKey struct{}

// precognitionOf returns the precognitive request that ctx is, if it is one.
func precognitionOf(ctx context.Context) (precognition, bool) {
	p, ok := ctx.Value(precognitionKey{}).(precognition)

	return p, ok
}

// validates reports whether the request validates the field of column.
func (p precognition) validates(column string) bool {
	return !p.named || slices.Contains(p.only, column)
}

// failuresOf returns err, a write's failure, with only the invalid fields
// that the request validates, or nil when it validates none of them.
func (p precognition) failuresOf(err error) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || !p.named {
		return err
	}
	fields := slices.DeleteFunc(slices.Clone(invalid.Fields), func(field validation.FieldError) bool {
		column, _, _ := strings.Cut(field.Field, ".")
		return !p.validates(column)
	})
	if len(fields) == 0 {
		return nil
	}

	return &web.InputError{Fields: fields, Bag: invalid.Bag}
}

// errPrecognitionValid stops a precognitive write once its input passed.
var errPrecognitionValid = errors.New("halogen: the precognitive request's input is valid")

// handlePrecognitiveRequests lets a precognitive request through to a
// write's route under its throttle, with the fields that it validates on its
// context, and marks the answer as precognitive.
func handlePrecognitiveRequests(r *web.Request, next web.Next) *web.Response {
	request, ok := precognitionIn(r.Header)
	if !ok {
		return next(r)
	}
	res := precognitionThrottle.Handle(r, func(r *web.Request) *web.Response {
		return next(r.WithContext(context.WithValue(r.Context(), precognitionKey{}, request)))
	})
	res.Header.Set("Precognition", "true")

	return res
}

// precognitionIn returns the precognitive request that header makes, if it
// makes one: Precognition: true, with the fields of the comma-separated
// lists of its Precognition-Validate-Only headers, when it has one.
func precognitionIn(header http.Header) (precognition, bool) {
	if header.Get("Precognition") != "true" {
		return precognition{}, false
	}
	request := precognition{}
	if only, ok := header["Precognition-Validate-Only"]; ok {
		request.named = true
		for _, field := range strings.Split(strings.Join(only, ","), ",") {
			if field = strings.TrimSpace(field); field != "" {
				request.only = append(request.only, field)
			}
		}
	}

	return request, true
}

// precognitive answers a precognitive write that ended with err: a 204 with
// Precognition-Success when its input passed, and its failure otherwise, as
// it is, such as the 422 of the fields that failed.
func precognitive(err error) *web.Response {
	switch {
	case errors.Is(err, errPrecognitionValid):
		res := web.NoContent()
		res.Header.Set("Precognition-Success", "true")
		if step, ok := errors.AsType[*stepValidated](err); ok {
			header, err := step.header()
			if err != nil {
				return web.Fail(err)
			}
			res.Header.Set(formStateHeader, header)
		}
		return res
	case err == nil:
		return web.Fail(errors.New("halogen: a precognitive request's write wrote: a resource's writes must stop once the input is valid"))
	default:
		return web.Fail(err)
	}
}

// prepared answers a precognitive run of an action once its modal's input
// was prepared with err: the run never starts, so a valid input is the 204
// of a write that stopped, and an invalid one the failures of the fields
// that the request validates.
func prepared(r *web.Request, err error) *web.Response {
	request, _ := precognitionOf(r)
	if err = request.failuresOf(err); err == nil {
		err = errPrecognitionValid
	}

	return precognitive(err)
}
