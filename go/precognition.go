package halogen

import (
	"context"
	"errors"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// A minute, counted apart, since a form sends them as the user fills it in.
var precognitionThrottle = middleware.ThrottlePerMinute(60).WithBucket("halogen.precognition")

type precognition struct {
	only  []string
	named bool
}

type precognitionKey struct{}

func precognitionOf(ctx context.Context) (precognition, bool) {
	p, ok := ctx.Value(precognitionKey{}).(precognition)

	return p, ok
}

// covers reports whether the request asks about path, as a name covers itself
// and what is under it: members covers members.0.name.
func (p precognition) covers(path string) bool {
	return !p.named || slices.ContainsFunc(p.only, func(name string) bool {
		return path == name || strings.HasPrefix(path, name+".")
	})
}

// validates reports whether the rules of the field column run, which also
// hold those of the fields of its items.
func (p precognition) validates(column string) bool {
	return p.covers(column) || slices.ContainsFunc(p.only, func(name string) bool {
		return strings.HasPrefix(name, column+".")
	})
}

func (p precognition) failuresOf(err error) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || !p.named {
		return err
	}
	fields := slices.DeleteFunc(slices.Clone(invalid.Fields), func(field validation.FieldError) bool {
		return !p.covers(field.Field)
	})
	if len(fields) == 0 {
		return nil
	}

	return &web.InputError{Fields: fields, Bag: invalid.Bag}
}

var errPrecognitionValid = errors.New("halogen: the precognitive request's input is valid")

// precognitive registers the routes whose handlers validate a Precognition
// request and stop before they write.
func precognitive(route *routing.Router) *routing.Router {
	return route.Precognitive().Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
}

const validateOnlyHeader = "Precognition-Validate-Only"

// The framework matches each name alone, never what is under it, so the header leaves the request once it is read.
func handlePrecognitiveRequests(r *web.Request, next web.Next) *web.Response {
	if !r.IsPrecognitive() {
		return next(r)
	}

	return precognitionThrottle.Handle(r, func(r *web.Request) *web.Response {
		request := precognitionIn(r.Header)
		r.Header.Del(validateOnlyHeader)

		return next(r.WithContext(context.WithValue(r.Context(), precognitionKey{}, request)))
	})
}

func precognitionIn(header http.Header) precognition {
	only, named := header[validateOnlyHeader]
	request := precognition{named: named}
	for _, field := range strings.Split(strings.Join(only, ","), ",") {
		if field = strings.TrimSpace(field); field != "" {
			request.only = append(request.only, field)
		}
	}

	return request
}

// A modal without fields validates nothing, so the framework has no success of its own to report.
func precognitionResponse(err error) *web.Response {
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

// prepared answers a precognitive request about the form of an action's modal or of a page, whose input failed with err.
func prepared(r *web.Request, inputs []bind.Input, hooks []bind.StepHook, operation schema.Operation, err error) *web.Response {
	request, _ := precognitionOf(r)
	if err = request.failuresOf(err); err != nil {
		return precognitionResponse(err)
	}
	var input map[string]any
	if len(hooks) > 0 {
		if input, err = r.Bind[map[string]any](); err != nil {
			return web.Fail(err)
		}
	}

	return precognitionResponse(stepValidation(r, inputs, hooks, operation, request, input))
}
