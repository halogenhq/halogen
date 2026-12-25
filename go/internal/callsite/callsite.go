// Package callsite tells where a host's code declares a builder, for the
// errors that a panel reports when it boots, as Laravel Go's router does for
// its routes.
package callsite

import (
	"errors"
	"fmt"
	"path/filepath"
	"reflect"
	"runtime"
	"slices"
	"strings"
)

const module = "halogenhq.dev/halogen"

// Site is the call that declares a builder. Its zero value is no place.
type Site struct {
	// Kept unresolved, since only an error reads them.
	pcs *[8]uintptr
}

// Here returns the call of the constructor that calls it.
func Here() Site {
	s := Site{new([8]uintptr)}
	runtime.Callers(2, s.pcs[:])

	return s
}

// Raised returns the host's line that a deferred function recovers a
// runtime error of, and false when Halogen or the framework raised it.
func Raised() (Site, bool) {
	var pcs [32]uintptr
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs[:])])
	for isRaising := false; ; {
		frame, more := frames.Next()
		switch {
		case strings.HasPrefix(frame.Function, "runtime."):
			isRaising = true
		case isRaising:
			// Callers' program counters point past their calls.
			return Site{&[8]uintptr{frame.PC + 1}}, !isHalogen(frame) && !isFramework(frame.Function)
		}
		if !more {
			return Site{}, false
		}
	}
}

// String returns the file and the line of the call, such as
// admin/products.go:33, or "" when no host's code made it.
func (s Site) String() string {
	if s.pcs == nil {
		return ""
	}
	callers := s.pcs[:]
	if end := slices.Index(callers, 0); end >= 0 {
		callers = callers[:end]
	}
	frames := runtime.CallersFrames(callers)
	for {
		frame, more := frames.Next()
		switch {
		case isFramework(frame.Function):
			return ""
		case !isHalogen(frame):
			dir, file := filepath.Split(frame.File)

			return fmt.Sprintf("%s:%d", filepath.ToSlash(filepath.Join(filepath.Base(dir), file)), frame.Line)
		}
		if !more {
			return ""
		}
	}
}

func isHalogen(frame runtime.Frame) bool {
	// The function of an external test's package starts with halogenhq.dev/halogen_test.
	own := strings.HasPrefix(frame.Function, module+".") || strings.HasPrefix(frame.Function, module+"/")

	return own && !strings.HasSuffix(frame.File, "_test.go")
}

// A builder that Halogen makes for itself has no host's code below it, only what registers the panel.
func isFramework(function string) bool {
	return function == "" || strings.HasPrefix(function, "go.laravel.com") || strings.HasPrefix(function, "runtime.")
}

type placed struct {
	at  string
	err error
}

func (p *placed) Error() string { return p.at + ": " + p.err.Error() }

func (p *placed) Unwrap() error { return p.err }

// At returns err with the site before each of its problems that names no
// place yet, so that a problem keeps the innermost builder's.
func (s Site) At(err error) error {
	if err == nil {
		return nil
	}
	at := s.String()
	if at == "" {
		return err
	}

	return each(err, func(problem error) error {
		if _, ok := errors.AsType[*placed](problem); ok {
			return problem
		}

		return &placed{at, problem}
	})
}

// Within returns err with owner before each of its problems, after its
// place, so that every line of a report says whose problem it tells.
func Within(owner string, err error) error {
	if err == nil {
		return nil
	}

	return each(err, func(problem error) error {
		if p, ok := problem.(*placed); ok { //nolint:errorlint // one within another error keeps that error's words
			return &placed{p.at, fmt.Errorf("%s: %w", owner, p.err)}
		}

		return fmt.Errorf("%s: %w", owner, problem)
	})
}

// An error that formats several others with %w unwraps to a list too, and is one problem.
var joined = reflect.TypeOf(errors.Join(errors.ErrUnsupported))

func each(err error, change func(problem error) error) error {
	if reflect.TypeOf(err) != joined {
		return change(err)
	}
	var problems []error
	for _, problem := range err.(interface{ Unwrap() []error }).Unwrap() {
		problems = append(problems, each(problem, change))
	}

	return errors.Join(problems...)
}
