package halogen

import (
	"encoding/json/jsontext"
	"errors"
	"net/http"
	"strings"

	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// A minute, counted apart, since a form sends them as the user fills it in.
var precognitionThrottle = middleware.ThrottlePerMinute(60).WithBucket("halogen.precognition")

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

		return next(r.WithContext(validate.WithPrecognition(r.Context(), request)))
	})
}

func precognitionIn(header http.Header) validate.Precognition {
	only, named := header[validateOnlyHeader]
	request := validate.Precognition{Named: named}
	for _, field := range strings.Split(strings.Join(only, ","), ",") {
		if field = strings.TrimSpace(field); field != "" {
			request.Only = append(request.Only, field)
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

// prepared answers a precognitive request about the form of an action's modal or of a page, whose input, values,
// failed with err.
func prepared(r *web.Request, values map[string]jsontext.Value, inputs []bind.Input, hooks []bind.StepHook, operation schema.Operation, err error) *web.Response {
	request, _ := validate.PrecognitionOf(r)
	if err = request.FailuresOf(err); err != nil {
		return precognitionResponse(err)
	}
	var input map[string]any
	if len(hooks) > 0 {
		if input, err = validate.Cleaned(r, values, inputs, operation); err != nil {
			return web.Fail(err)
		}
	}

	return precognitionResponse(stepValidation(r, inputs, hooks, operation, request, input))
}
