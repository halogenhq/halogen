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

func (p precognition) validates(column string) bool {
	return !p.named || slices.Contains(p.only, column)
}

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

var errPrecognitionValid = errors.New("halogen: the precognitive request's input is valid")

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

func prepared(r *web.Request, err error) *web.Response {
	request, _ := precognitionOf(r)
	if err = request.failuresOf(err); err == nil {
		err = errPrecognitionValid
	}

	return precognitive(err)
}
